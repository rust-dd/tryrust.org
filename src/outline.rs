use topcoat::{
    Result,
    context::Cx,
    router::{HeaderValue, header::SET_COOKIE},
    runtime::{Event, Signal, shard},
    view::{View, view},
};

use crate::{
    app::PROGRESS_COOKIE,
    exercises::EXERCISES,
    instruction::{CATEGORIES, category_colors, in_category},
};

/// The bar across the top. Re-rendered whenever the exercise changes, so it also saves progress.
#[shard("/shard/progress")]
pub async fn progress_bar(cx: &Cx, exercise: Signal<usize>) -> Result<impl View> {
    let completed = exercise.get().min(EXERCISES.len());
    let percent = completed * 100 / EXERCISES.len();
    let cookie = HeaderValue::from_str(&format!(
        "{PROGRESS_COOKIE}={completed}; Path=/; Max-Age=31536000; SameSite=Lax"
    ))?;
    Ok(view! {
        ((SET_COOKIE, cookie))
        <div class="w-full h-0.5 bg-[#202126] flex-shrink-0">
            <div
                class="h-full bg-gradient-to-r from-[#4cf490] to-[#8a38f5] transition-all duration-500"
                style=(format!("width: {percent}%"))
            ></div>
        </div>
    })
}

/// The course outline in the desktop sidebar.
#[shard("/shard/outline")]
pub async fn outline(cx: &Cx, exercise: Signal<usize>, step: Signal<usize>) -> Result<impl View> {
    let current = exercise.get().min(EXERCISES.len());
    Ok(view! {
        <div class="p-3">
            for category in CATEGORIES {
                let (dot, _) = category_colors(category);
                <div class="mb-3">
                    <div class="flex items-center gap-1.5 mb-1 px-2">
                        <div class=(format!("w-1.5 h-1.5 rounded-full {dot}"))></div>
                        <span
                            class="text-[10px] font-semibold uppercase tracking-wider text-zinc-500"
                        >
                            (*category)
                        </span>
                    </div>
                    for (index, item) in in_category(category) {
                        let is_current = index == current;
                        let is_done = index < current;
                        <button
                            class=(if is_current {
                                "w-full text-left px-2 py-1 rounded text-[12px] text-white bg-white/[0.06] font-medium truncate"
                            } else if is_done {
                                "w-full text-left px-2 py-1 rounded text-[12px] text-zinc-500 hover:text-zinc-300 hover:bg-white/[0.03] transition-colors truncate"
                            } else {
                                "w-full text-left px-2 py-1 rounded text-[12px] text-zinc-600 hover:text-zinc-400 hover:bg-white/[0.03] transition-colors truncate"
                            })
                            @click=$(|_e: Event| {
                                exercise.set(index);
                                step.set(0)
                            })
                        >
                            if is_done {
                                <span class="text-[#4cf490] mr-1">"✓"</span>
                            }
                            (item.title)
                        </button>
                    }
                </div>
            }
        </div>
        <div class="mt-auto p-3 border-t border-[#202126]">
            <div class="flex items-center justify-between mb-1">
                <span class="text-[10px] text-zinc-600 tabular-nums">
                    (current)
                    "/"
                    (EXERCISES.len())
                    " completed"
                </span>
                if current > 0 {
                    <button
                        class="text-[10px] text-zinc-700 hover:text-zinc-400 transition-colors"
                        title="Reset all progress"
                        @click=$(|_e: Event| {
                            exercise.set(0);
                            step.set(0)
                        })
                    >
                        "Reset"
                    </button>
                }
            </div>
            <span class="text-[10px] text-zinc-700">
                "Powered by "
                <a
                    href="https://github.com/rust-dd"
                    target="_blank"
                    class="text-zinc-600 hover:text-[#4cf490] transition-colors"
                >
                    "rust-dd"
                </a>
            </span>
        </div>
    })
}
