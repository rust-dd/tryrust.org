use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal, shard},
    view::{Unescaped, View, component, view},
};

use crate::{
    app::State,
    exercises::{EXERCISES, Exercise},
    highlight::highlight_rust,
};

pub const CATEGORIES: &[&str] = &["Basics", "Intermediate", "Advanced", "Projects"];

/// Dot and text colour of a category.
pub fn category_colors(category: &str) -> (&'static str, &'static str) {
    match category {
        "Basics" => ("bg-[#4cf490]", "text-[#4cf490]"),
        "Intermediate" => ("bg-[#02befa]", "text-[#02befa]"),
        "Advanced" => ("bg-[#a880ff]", "text-[#a880ff]"),
        _ => ("bg-[#fbdc8e]", "text-[#fbdc8e]"),
    }
}

pub fn in_category(category: &str) -> Vec<(usize, &'static Exercise)> {
    EXERCISES
        .iter()
        .enumerate()
        .filter(|(_, exercise)| exercise.category == category)
        .collect()
}

#[component]
pub async fn instructions(cx: &Cx, state: &State) -> Result<impl View> {
    let state = state.clone();
    Ok(view! {
        catalog(
            exercise: state.exercise,
            step: state.step,
            input: state.input,
            hint: state.hint,
            theory: state.theory
        )
    })
}

/// The exercise list with the current one expanded; re-rendered when the exercise or step changes.
#[shard("/shard/catalog")]
async fn catalog(
    cx: &Cx,
    exercise: Signal<usize>,
    step: Signal<usize>,
    input: Signal<String>,
    hint: Signal<String>,
    theory: Signal<usize>,
) -> Result<impl View> {
    let current_exercise = exercise.get().min(EXERCISES.len());
    let current_step = step.get();

    Ok(view! {
        <div class="flex flex-col h-full bg-[#141416]">
            <div id="catalog" class="flex-1 overflow-y-auto">
                for category in CATEGORIES {
                    let exercises = in_category(category);
                    let (dot, text) = category_colors(category);
                    let done = exercises
                        .iter()
                        .filter(|(index, _)| *index < current_exercise)
                        .count();
                    <div class="border-b border-[#202126]">
                        <div class="flex items-center gap-2 px-4 py-2.5">
                            <div class=(format!("w-2 h-2 rounded-full {dot}"))></div>
                            <span
                                class=(format!(
                                    "text-[11px] font-semibold uppercase tracking-wider {text}",
                                ))
                            >
                                (*category)
                            </span>
                            <span
                                class="text-[10px] text-zinc-700 ml-auto tabular-nums"
                            >
                                (done)
                                "/"
                                (exercises.len())
                            </span>
                        </div>
                        <div class="pb-1">
                            for (index, item) in exercises {
                                let is_current = index == current_exercise;
                                let is_done = index < current_exercise;
                                <div id=(is_current.then_some("current-exercise"))>
                                    <button
                                        class=(if is_current {
                                            "w-full text-left flex items-center gap-2.5 px-4 py-2 bg-white/[0.04]"
                                        } else {
                                            "w-full text-left flex items-center gap-2.5 px-4 py-1.5 hover:bg-white/[0.02] transition-colors"
                                        })
                                        title=(item.description)
                                        @click=$(|_e: Event| {
                                            exercise.set(index);
                                            step.set(0);
                                            hint.set("".to_owned())
                                        })
                                    >
                                        if is_done {
                                            <div
                                                class="w-4 h-4 rounded-full bg-[#4cf49033] flex items-center justify-center shrink-0"
                                            >
                                                <span class="text-[9px] text-[#4cf490]">"✓"</span>
                                            </div>
                                        } else if is_current {
                                            <div
                                                class="w-4 h-4 rounded-full border-2 border-[#fbdc8e] shrink-0"
                                            >
                                                <div
                                                    class="w-1.5 h-1.5 rounded-full bg-[#fbdc8e] m-auto mt-[3px]"
                                                ></div>
                                            </div>
                                        } else {
                                            <div
                                                class="w-4 h-4 rounded-full border border-zinc-700 shrink-0"
                                            ></div>
                                        }
                                        <span
                                            class=(if is_current {
                                                "text-[13px] text-white font-medium truncate"
                                            } else if is_done {
                                                "text-[13px] text-zinc-500 truncate"
                                            } else {
                                                "text-[13px] text-zinc-600 truncate"
                                            })
                                        >
                                            (item.title)
                                        </span>
                                        if is_current && item.steps.len() > 1 {
                                            <span
                                                class="text-[10px] text-zinc-700 ml-auto tabular-nums shrink-0"
                                            >
                                                (current_step)
                                                "/"
                                                (item.steps.len())
                                            </span>
                                        }
                                    </button>
                                    if is_current {
                                        current_exercise_body(
                                            index: index,
                                            step_index: current_step,
                                            input: &input,
                                            hint: &hint,
                                            theory: &theory
                                        )
                                    }
                                </div>
                            }
                        </div>
                    </div>
                }
                if current_exercise >= EXERCISES.len() {
                    completion()
                }
            </div>
        </div>
    })
}

#[component]
async fn current_exercise_body(
    cx: &Cx,
    index: usize,
    step_index: usize,
    input: &Signal<String>,
    hint: &Signal<String>,
    theory: &Signal<usize>,
) -> Result<impl View> {
    let item = &EXERCISES[index];
    let theory_key = index + 1;

    Ok(view! {
        <div class="px-4 pb-3 fade-in">
            <p class="text-[12px] text-zinc-500 leading-relaxed pl-6 mb-2">
                (item.description)
            </p>
            <div class="pl-6 mb-3">
                <button
                    class="text-[10px] text-zinc-600 hover:text-[#02befa] transition-colors flex items-center gap-1"
                    @click=$(|_e: Event| {
                        if theory.get() == theory_key {
                            theory.set(0)
                        } else {
                            theory.set(theory_key)
                        }
                    })
                >
                    <span class="text-[9px]">
                        $(if theory.get() == theory_key { "▾" } else { "▸" })
                    </span>
                    $(if theory.get() == theory_key { "Hide theory" } else { "Theory" })
                </button>
                <p
                    class="text-[11px] text-zinc-400 leading-relaxed mt-1.5 bg-[#02befa0d] rounded px-2.5 py-2 border-l-2 border-[#02befa33] fade-in"
                    :hidden=$(theory.get() != theory_key)
                >
                    (item.theory)
                </p>
            </div>
            <div class="flex flex-col gap-1.5 pl-2">
                for (position, step) in item.steps.iter().enumerate() {
                    let done = position < step_index;
                    let current = position == step_index;
                    let code = step.code;
                    let hint_key = format!("{index}-{position}");
                    <div
                        class=(if done || current {
                            "flex gap-2 items-start"
                        } else {
                            "flex gap-2 items-start opacity-30"
                        })
                    >
                        <div class="flex flex-col items-center pt-1 shrink-0 w-4">
                            if done {
                                <div class="w-2 h-2 rounded-full bg-[#4cf49080]"></div>
                            } else if current {
                                <div class="w-2 h-2 rounded-full bg-[#fbdc8e]"></div>
                            } else {
                                <div class="w-1.5 h-1.5 rounded-full bg-zinc-700 mt-0.5"></div>
                            }
                        </div>
                        <div class="flex-1 min-w-0">
                            <span
                                class=(if done {
                                    "text-[11px] text-[#4cf490b3] block mb-1"
                                } else if current {
                                    "text-[11px] text-[#fbdc8ee6] font-medium block mb-1"
                                } else {
                                    "text-[11px] text-zinc-600 block mb-1"
                                })
                            >
                                (step.label)
                            </span>
                            <div
                                class=(if current {
                                    "rounded bg-[#0d0d0e] hover:bg-[#1e1e1e] cursor-pointer transition-colors px-2.5 py-1.5 overflow-x-auto border step-pulse"
                                } else {
                                    "rounded bg-[#0d0d0e] hover:bg-[#1e1e1e] cursor-pointer transition-colors px-2.5 py-1.5 overflow-x-auto"
                                })
                                @click=$(|_e: Event| {
                                    input.set(code.to_owned());
                                    raw!("focusCodeInput()")
                                })
                            >
                                <code
                                    class="text-[11px] font-mono whitespace-pre-wrap break-all leading-relaxed"
                                >
                                    (Unescaped::new_unchecked(
                                        highlight_rust(step.display.unwrap_or(step.code)),
                                    ))
                                </code>
                            </div>
                            if let Some(text) = step.hint.filter(|_| current) {
                                <div class="mt-1">
                                    <button
                                        class="text-[10px] text-zinc-600 hover:text-[#fbdc8e] transition-colors"
                                        @click=$(|_e: Event| {
                                            if hint.get() == hint_key {
                                                hint.set("".to_owned())
                                            } else {
                                                hint.set(hint_key.to_owned())
                                            }
                                        })
                                    >
                                        $(if hint.get() == hint_key {
                                            "Hide hint"
                                        } else {
                                            "? Hint"
                                        })
                                    </button>
                                    <p
                                        class="text-[11px] text-[#fbdc8e99] bg-[#fbdc8e0d] rounded px-2 py-1 mt-1 fade-in"
                                        :hidden=$(hint.get() != hint_key)
                                    >
                                        (text)
                                    </p>
                                </div>
                            }
                        </div>
                    </div>
                }
            </div>
        </div>
    })
}

#[component]
async fn completion(cx: &Cx) -> Result<impl View> {
    let links = [
        ("https://doc.rust-lang.org/book/", "The Rust Book"),
        ("https://www.rust-lang.org/", "rust-lang.org"),
        ("https://docs.rs/", "docs.rs"),
        ("https://crates.io/", "crates.io"),
        ("https://users.rust-lang.org/", "Rust Forum"),
    ];
    Ok(view! {
        <div class="p-5">
            <div class="flex flex-col gap-4 items-center text-center pt-4 celebrate">
                <div class="text-4xl">"🎉"</div>
                <h2 class="text-lg font-semibold">"All done!"</h2>
                <p class="text-zinc-500 text-[13px] leading-relaxed max-w-[280px]">
                    "You've completed all exercises. Keep learning:"
                </p>
            </div>
            <div class="flex flex-col gap-0.5 mt-4">
                for (href, text) in links {
                    <a
                        href=(href)
                        target="_blank"
                        rel="noopener"
                        class="flex items-center gap-2 text-[13px] text-zinc-500 hover:text-[#fbdc8e] transition-colors py-1.5 px-3 rounded hover:bg-white/[0.03]"
                    >
                        <span class="text-zinc-700">"→"</span>
                        <span>(text)</span>
                    </a>
                }
            </div>
        </div>
    })
}
