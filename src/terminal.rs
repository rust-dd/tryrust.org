use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal, procedure, record, shard},
    view::{View, component, view},
};

use crate::{app::State, exercises::EXERCISES, sandbox};

const MAX_ENTRIES: usize = 200;
const MAX_COMMANDS: usize = 100;

/// One line of terminal output; `kind` is `input`, `success`, `error` or `system`.
#[record]
#[derive(Clone)]
pub struct Entry {
    pub kind: String,
    pub text: String,
}

impl Entry {
    fn new(kind: &str, text: impl Into<String>) -> Self {
        Self {
            kind: kind.to_owned(),
            text: text.into(),
        }
    }
}

/// The terminal after running one command.
#[record]
#[derive(Clone)]
pub struct Turn {
    pub session: String,
    pub exercise: usize,
    pub step: usize,
    pub entries: Vec<Entry>,
    pub commands: Vec<String>,
}

fn keep_last<T>(items: &mut Vec<T>, max: usize) {
    if items.len() > max {
        items.drain(..items.len() - max);
    }
}

/// Runs a command typed into the terminal and advances the exercise when it matches the current step.
#[procedure("/api/terminal")]
async fn submit(
    cx: &Cx,
    session: String,
    exercise: usize,
    step: usize,
    mut entries: Vec<Entry>,
    mut commands: Vec<String>,
    code: String,
) -> Result<Turn> {
    let code = code.trim().to_owned();
    let mut turn_exercise = exercise.min(EXERCISES.len());
    let mut turn_step = step;
    commands.push(code.clone());
    keep_last(&mut commands, MAX_COMMANDS);

    if code.eq_ignore_ascii_case("clear") {
        return Ok(Turn {
            session,
            exercise: turn_exercise,
            step: turn_step,
            entries: Vec::new(),
            commands,
        });
    }

    entries.push(Entry::new("input", code.clone()));
    let (session, dir) = sandbox::ensure_session(&session).await?;
    let outcome = sandbox::run_step(&dir, &code).await?;
    let text = outcome.text.trim().to_owned();
    if text.contains("error") {
        entries.push(Entry::new("error", text));
    } else {
        entries.push(Entry::new(
            "success",
            if text.is_empty() { "OK".to_owned() } else { text },
        ));
        if let Some(current) = EXERCISES.get(turn_exercise)
            && current
                .steps
                .get(turn_step)
                .is_some_and(|expected| expected.code == code)
        {
            if turn_step + 1 < current.steps.len() {
                turn_step += 1;
            } else {
                turn_step = 0;
                turn_exercise += 1;
                entries.push(Entry::new("system", format!("Exercise complete: {}", current.title)));
            }
        }
    }
    keep_last(&mut entries, MAX_ENTRIES);
    Ok(Turn {
        session,
        exercise: turn_exercise,
        step: turn_step,
        entries,
        commands,
    })
}

#[component]
pub async fn terminal(cx: &Cx, state: &State) -> Result<impl View> {
    let State {
        session,
        exercise,
        step,
        entries,
        commands,
        input,
        busy,
        ..
    } = state.clone();
    let cursor = topcoat::runtime::signal(cx, || None::<usize>);

    Ok(view! {
        <div class="flex flex-col h-full bg-[#060606]">
            terminal_output(entries: entries.clone())
            <div
                class="flex items-center gap-2 px-4 py-2.5 border-t border-white/[0.06] bg-white/[0.02]"
            >
                <span
                    class="text-[#fbdc8e99] font-mono text-sm select-none shrink-0 font-bold"
                >
                    ">"
                </span>
                <input
                    id="code-input"
                    type="text"
                    autocomplete="off"
                    spellcheck="false"
                    autofocus=""
                    class="flex-1 bg-transparent outline-none text-zinc-200 font-mono text-[13px] placeholder:text-zinc-700 caret-[#fbdc8e]"
                    :disabled=$(busy.get())
                    :placeholder=$(if busy.get() {
                        "Compiling..."
                    } else {
                        "Type Rust code..."
                    })
                    :value=$(input.get())
                    @input=$(|e: Event| input.set(e.target.value))
                    @keydown=$(async |e: Event| {
                        // `return` inside these closures only leaves the enclosing `if`, so branches nest instead.
                        if e.key == "Enter" {
                            let code = input.get();
                            let ready = if busy.get() {
                                false
                            } else {
                                !code.trim().is_empty()
                            };
                            if ready {
                                busy.set(true);
                                input.set("".to_owned());
                                cursor.set(None);
                                let turn = submit(
                                    session.get(),
                                    exercise.get(),
                                    step.get(),
                                    entries.get(),
                                    commands.get(),
                                    code,
                                ).await;
                                session.set(turn.session);
                                exercise.set(turn.exercise);
                                step.set(turn.step);
                                entries.set(turn.entries);
                                commands.set(turn.commands);
                                busy.set(false);
                                raw!("focusCodeInput()");
                            }
                        } else if e.key == "ArrowUp" {
                            e.prevent_default();
                            let count = commands.read().len();
                            if count > 0 {
                                let position = if cursor.get().is_some() {
                                    let current = cursor.get().unwrap();
                                    if current > 0 { current - 1 } else { 0 }
                                } else {
                                    count - 1
                                };
                                input.set(commands.read().index(position).to_owned());
                                cursor.set(Some(position));
                            }
                        } else if e.key == "ArrowDown" {
                            if cursor.get().is_some() {
                                e.prevent_default();
                                let next = cursor.get().unwrap() + 1;
                                if next < commands.read().len() {
                                    input.set(commands.read().index(next).to_owned());
                                    cursor.set(Some(next));
                                } else {
                                    input.set("".to_owned());
                                    cursor.set(None);
                                }
                            }
                        }
                    })
                >
                <div
                    class="w-3.5 h-3.5 border-[1.5px] border-[#fbdc8e4d] border-t-[#fbdc8e] rounded-full animate-spin shrink-0"
                    :hidden=$(!busy.get())
                ></div>
            </div>
        </div>
    })
}

/// The scrollback, re-rendered on the server whenever a command adds to it.
#[shard("/shard/terminal")]
async fn terminal_output(cx: &Cx, entries: Signal<Vec<Entry>>) -> Result<impl View> {
    let entries = entries.get();
    Ok(view! {
        <div
            id="term-out"
            class="flex-1 overflow-y-auto p-4 font-mono text-[13px] leading-relaxed"
        >
            if entries.is_empty() {
                <div class="flex flex-col gap-2 mb-4 fade-in">
                    <div class="flex items-center gap-2 mb-1">
                        <span class="text-[#fbdc8ecc] text-lg font-bold">">"</span>
                        <span class="text-zinc-400 font-semibold">"Try Rust"</span>
                        <span class="text-zinc-700 text-[11px]">"v1.0"</span>
                    </div>
                    <span class="text-zinc-600 text-[12px]">
                        "Interactive Rust tutorial in your browser."
                    </span>
                    <span class="text-zinc-700 text-[12px]">
                        "Click a code snippet on the right, or type below."
                    </span>
                    <div class="flex gap-3 mt-1">
                        <span class="text-zinc-700 text-[11px]">
                            "arrow-up/down history"
                        </span>
                        <span class="text-zinc-800">"·"</span>
                        <span class="text-zinc-700 text-[11px]">
                            "\"clear\" to reset"
                        </span>
                    </div>
                </div>
            }
            for entry in &entries {
                match entry.kind.as_str() {
                    "input" => {
                        <div class="flex gap-2 py-0.5">
                            <span
                                class="text-[#fbdc8eb3] select-none shrink-0 font-bold"
                            >
                                ">"
                            </span>
                            <span class="text-zinc-200">(&entry.text)</span>
                        </div>
                    }
                    "error" => {
                        <div class="flex gap-2 py-0.5">
                            <span class="text-[#ff4c4cb3] select-none shrink-0">
                                "!"
                            </span>
                            <span class="text-[#ff4c4cb3]">(&entry.text)</span>
                        </div>
                    }
                    "system" => {
                        <div class="flex gap-2 py-0.5 celebrate">
                            <span class="text-[#fbdc8eb3] select-none shrink-0">
                                "*"
                            </span>
                            <span class="text-[#fbdc8ecc] font-medium">
                                (&entry.text)
                            </span>
                        </div>
                    }
                    _ => {
                        <div class="flex gap-2 py-0.5">
                            <span class="text-[#4cf490b3] select-none shrink-0">
                                "~"
                            </span>
                            <span class="text-[#4cf490b3]">(&entry.text)</span>
                        </div>
                    }
                }
            }
        </div>
    })
}
