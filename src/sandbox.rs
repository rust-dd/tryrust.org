//! Compiles and runs visitors' code with `cargo run`, one throwaway crate per session.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::LazyLock,
    time::{Duration, SystemTime},
};

use regex::Regex;
use tokio::{process::Command, sync::Semaphore, time::timeout};
use topcoat::{Error, Result};

const SESSIONS: &str = "./sessions";
const RUN_TIMEOUT: Duration = Duration::from_secs(30);
const SESSION_TTL: Duration = Duration::from_secs(60 * 60);
const MAX_CODE_BYTES: usize = 20_000;
const MAX_OUTPUT_BYTES: usize = 20_000;

/// One build at a time: the instance is small and rustc needs most of its memory.
static BUILDS: Semaphore = Semaphore::const_new(1);

/// Session ids are 32 hex digits the server generated; anything else could escape `sessions/`.
fn session_dir(id: &str) -> Option<PathBuf> {
    let valid = id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit());
    let dir = Path::new(SESSIONS).join(id);
    (valid && dir.is_dir()).then_some(dir)
}

async fn create_session() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| Error::msg("no randomness for a session id"))?;
    let id = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let dir = Path::new(SESSIONS).join(&id);
    let output = Command::new("cargo")
        .args(["new", "--bin", "--vcs", "none", "--name", &format!("tryrust-{id}")])
        .arg(&dir)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .await?;
    if !output.status.success() {
        tracing::error!("cargo new failed: {}", String::from_utf8_lossy(&output.stderr));
        return Err(Error::msg("failed to create a session"));
    }
    // A standalone workspace, so cargo never climbs into the server's own manifest.
    let manifest = dir.join("Cargo.toml");
    let mut contents = tokio::fs::read_to_string(&manifest).await?;
    contents.push_str("\n[workspace]\n");
    tokio::fs::write(&manifest, contents).await?;
    Ok(id)
}

/// The session's directory, creating a new session when `id` is unknown or expired.
pub async fn ensure_session(id: &str) -> Result<(String, PathBuf)> {
    if let Some(dir) = session_dir(id) {
        return Ok((id.to_owned(), dir));
    }
    let id = create_session().await?;
    let dir = session_dir(&id).ok_or_else(|| Error::msg("the new session is missing"))?;
    Ok((id, dir))
}

/// Appends `code` to `main`, as if typed into a REPL, and runs the program.
/// Earlier output lines are commented out so each step only prints its own result.
pub async fn run_step(dir: &Path, code: &str) -> Result<Outcome> {
    let file = dir.join("src/main.rs");
    let previous = tokio::fs::read_to_string(&file).await?;
    let mut lines = previous.lines().map(String::from).collect::<Vec<_>>();
    for line in &mut lines {
        if line.starts_with("    print") || line.ends_with("();") {
            *line = format!("//{line}");
        }
    }
    let insert_at = lines.iter().rposition(|line| line.trim() == "}").unwrap_or(lines.len());
    lines.insert(insert_at, format!("    {code};"));
    tokio::fs::write(&file, lines.join("\n") + "\n").await?;

    let outcome = build_and_run(dir, code).await?;
    if outcome.failed {
        tokio::fs::write(&file, previous).await?;
    }
    Ok(outcome)
}

/// Replaces `main.rs` with `code`, wrapping it in `fn main` when it has none, and runs it.
pub async fn run_program(dir: &Path, code: &str) -> Result<Outcome> {
    let source = if code.contains("fn main") {
        code.to_owned()
    } else {
        format!("fn main() {{\n{code}\n}}")
    };
    tokio::fs::write(dir.join("src/main.rs"), source).await?;
    build_and_run(dir, code).await
}

pub struct Outcome {
    pub text: String,
    pub failed: bool,
}

async fn build_and_run(dir: &Path, code: &str) -> Result<Outcome> {
    if code.len() > MAX_CODE_BYTES {
        return Ok(Outcome {
            text: format!("error: the code is longer than {MAX_CODE_BYTES} bytes"),
            failed: true,
        });
    }
    let _build = BUILDS.acquire().await?;
    let _ = Command::new("rustfmt").arg(dir.join("src/main.rs")).output().await;
    let run = Command::new("cargo")
        .arg("run")
        .arg("--manifest-path")
        .arg(dir.join("Cargo.toml"))
        .env("CARGO_BUILD_JOBS", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .output();
    let Ok(output) = timeout(RUN_TIMEOUT, run).await else {
        return Ok(Outcome {
            text: format!("error: stopped after {} seconds", RUN_TIMEOUT.as_secs()),
            failed: true,
        });
    };
    let output = output?;
    if output.status.success() {
        return Ok(Outcome {
            text: truncate(String::from_utf8_lossy(&output.stdout).into_owned()),
            failed: false,
        });
    }
    static ERRORS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"error.+").unwrap());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let errors = ERRORS
        .find_iter(&stderr)
        .map(|found| found.as_str())
        .collect::<Vec<_>>();
    let text = if errors.is_empty() {
        stderr.into_owned()
    } else {
        errors.join("\n")
    };
    Ok(Outcome {
        text: truncate(text),
        failed: true,
    })
}

fn truncate(mut text: String) -> String {
    if text.len() > MAX_OUTPUT_BYTES {
        let mut cut = MAX_OUTPUT_BYTES;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        text.truncate(cut);
        text.push_str("\n… output truncated");
    }
    text
}

/// Deletes sessions untouched for an hour; each one keeps a build directory on disk.
pub async fn sweep_sessions() {
    loop {
        if let Ok(mut entries) = tokio::fs::read_dir(SESSIONS).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                // `main.rs` is rewritten on every run, unlike the session directory itself.
                let stale = tokio::fs::metadata(entry.path().join("src/main.rs"))
                    .await
                    .and_then(|meta| meta.modified())
                    .ok()
                    .and_then(|modified| SystemTime::now().duration_since(modified).ok())
                    .is_some_and(|age| age > SESSION_TTL);
                if stale {
                    let _ = tokio::fs::remove_dir_all(entry.path()).await;
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(10 * 60)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::{session_dir, truncate};

    #[test]
    fn session_ids_cannot_leave_the_sessions_directory() {
        for id in ["", "../etc", "abc; rm -rf /", "0123456789abcdef0123456789abcdeg"] {
            assert!(session_dir(id).is_none(), "{id}");
        }
    }

    #[test]
    fn long_output_is_cut_on_a_char_boundary() {
        let text = truncate("é".repeat(15_000));
        assert!(text.ends_with("output truncated"));
        assert!(text.len() < 20_100);
    }
}
