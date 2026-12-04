use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal, procedure, record, shard, signal},
    view::{View, component, view},
};

use crate::{sandbox, terminal::Entry};

const MAX_RUNS: usize = 50;

#[record]
#[derive(Clone)]
pub struct Run {
    pub session: String,
    pub output: Vec<Entry>,
}

/// Runs the playground's whole program.
#[procedure("/api/playground")]
async fn run_playground(cx: &Cx, session: String, mut output: Vec<Entry>, code: String) -> Result<Run> {
    let (session, dir) = sandbox::ensure_session(&session).await?;
    let outcome = sandbox::run_program(&dir, &code).await?;
    let text = outcome.text.trim().to_owned();
    let kind = if text.contains("error") { "error" } else { "success" };
    output.push(Entry {
        kind: kind.to_owned(),
        text: if text.is_empty() { "OK".to_owned() } else { text },
    });
    if output.len() > MAX_RUNS {
        output.drain(..output.len() - MAX_RUNS);
    }
    Ok(Run { session, output })
}

#[component]
pub async fn playground(cx: &Cx, session: &Signal<String>) -> Result<impl View> {
    let code = signal(cx, || {
        "fn main() {\n    println!(\"Hello, playground!\");\n}".to_owned()
    });
    let output = signal(cx, Vec::<Entry>::new);
    let running = signal(cx, || false);
    let empty = Vec::<Entry>::new();

    Ok(view! {
        <div class="flex flex-col h-full bg-[#141416]">
            <div
                class="flex items-center justify-between px-4 py-2 border-b border-[#202126]"
            >
                <div class="flex items-center gap-2">
                    <span
                        class="text-[11px] font-semibold uppercase tracking-wider text-[#fbdc8e]"
                    >
                        "Playground"
                    </span>
                    <span class="text-[10px] text-zinc-700">"Ctrl+Enter to run"</span>
                </div>
                <div class="flex items-center gap-2">
                    <button
                        class="text-[10px] text-zinc-600 hover:text-zinc-400 transition-colors"
                        @click=$(|_e: Event| output.set(empty.clone()))
                    >
                        "Clear"
                    </button>
                    <button
                        id="playground-run"
                        :class=$(if running.get() {
                            "px-3 py-1 text-[11px] font-medium rounded bg-zinc-700/30 text-zinc-500 cursor-not-allowed"
                        } else {
                            "px-3 py-1 text-[11px] font-medium rounded bg-[#4cf49033] text-[#4cf490] hover:bg-[#4cf4904d] transition-colors"
                        })
                        :disabled=$(running.get())
                        @click=$(async |_e: Event| {
                            let ready = if running.get() {
                                false
                            } else {
                                !code.get().trim().is_empty()
                            };
                            if ready {
                                running.set(true);
                                let run = run_playground(
                                    session.get(),
                                    output.get(),
                                    code.get(),
                                ).await;
                                session.set(run.session);
                                output.set(run.output);
                                running.set(false);
                            }
                        })
                    >
                        $(if running.get() { "Running..." } else { "Run" })
                    </button>
                </div>
            </div>
            <div class="flex-1 min-h-0 overflow-hidden">
                <textarea
                    class="w-full h-full bg-[#060606] text-zinc-200 font-mono text-[13px] leading-relaxed p-4 resize-none outline-none placeholder:text-zinc-700 caret-[#fbdc8e]"
                    spellcheck="false"
                    placeholder="Write your Rust code here..."
                    @input=$(|e: Event| code.set(e.target.value))
                    @keydown=$(|e: Event| {
                        if e.key == "Enter" {
                            let shortcut = if e.ctrl_key { true } else { e.meta_key };
                            if shortcut {
                                e.prevent_default();
                                raw!("document.getElementById('playground-run')?.click()");
                            }
                        }
                    })
                >
                    (code.get_untracked())
                </textarea>
            </div>
            playground_output(output: output.clone(), running: running.clone())
        </div>
    })
}

#[shard("/shard/playground")]
async fn playground_output(cx: &Cx, output: Signal<Vec<Entry>>, running: Signal<bool>) -> Result<impl View> {
    let output = output.get();
    let output_is_empty = output.is_empty();
    Ok(view! {
        <div
            :class=$(if running.get() {
                "border-t border-[#202126] max-h-[40%] overflow-y-auto p-4 font-mono text-[13px] leading-relaxed bg-[#060606]"
            } else {
                if output_is_empty {
                    "hidden"
                } else {
                    "border-t border-[#202126] max-h-[40%] overflow-y-auto p-4 font-mono text-[13px] leading-relaxed bg-[#060606]"
                }
            })
        >
            for entry in &output {
                <div class="flex gap-2 py-0.5">
                    if entry.kind == "error" {
                        <span class="text-[#ff4c4cb3] select-none shrink-0">"!"</span>
                        <span class="text-[#ff4c4cb3] whitespace-pre-wrap">
                            (&entry.text)
                        </span>
                    } else {
                        <span class="text-[#4cf490b3] select-none shrink-0">"~"</span>
                        <span class="text-[#4cf490b3] whitespace-pre-wrap">
                            (&entry.text)
                        </span>
                    }
                </div>
            }
            <div class="flex items-center gap-2 py-0.5" :hidden=$(!running.get())>
                <div
                    class="w-3 h-3 border-[1.5px] border-[#fbdc8e4d] border-t-[#fbdc8e] rounded-full animate-spin"
                ></div>
                <span class="text-zinc-600 text-[12px]">"Compiling..."</span>
            </div>
        </div>
    })
}
