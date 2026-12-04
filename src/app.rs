use topcoat::{
    Result,
    asset::asset,
    context::Cx,
    router::{header::COOKIE, page, request::headers},
    runtime::{Event, Signal, signal},
    view::{View, component, view},
};

use crate::{
    exercises::EXERCISES,
    instruction::instructions,
    outline::{outline, progress_bar},
    playground::playground,
    terminal::{Entry, terminal},
};

pub const PROGRESS_COOKIE: &str = "tryrust_progress";

const TAB_ACTIVE: &str = "flex-1 py-2 text-xs font-medium text-[#4cf490] border-b border-[#4cf490]";
const TAB_IDLE: &str = "flex-1 py-2 text-xs font-medium text-zinc-600";
const MODE_ACTIVE: &str = "px-2 py-0.5 text-[11px] font-medium rounded text-white bg-white/[0.08]";
const MODE_IDLE: &str =
    "px-2 py-0.5 text-[11px] font-medium rounded text-zinc-500 hover:text-zinc-300 transition-colors";

/// Everything the page shares between its panels.
#[derive(Clone)]
pub struct State {
    pub session: Signal<String>,
    pub exercise: Signal<usize>,
    pub step: Signal<usize>,
    pub entries: Signal<Vec<Entry>>,
    pub commands: Signal<Vec<String>>,
    pub input: Signal<String>,
    pub busy: Signal<bool>,
    pub hint: Signal<String>,
    pub theory: Signal<usize>,
}

/// The exercise the visitor reached, kept in a cookie so the first render already shows it.
fn saved_exercise(cx: &Cx) -> usize {
    headers(cx)
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == PROGRESS_COOKIE)
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .filter(|index| *index <= EXERCISES.len())
        .unwrap_or_default()
}

#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    let saved = saved_exercise(cx);
    let state = State {
        session: signal(cx, String::new),
        exercise: signal(cx, || saved),
        step: signal(cx, || 0usize),
        entries: signal(cx, Vec::<Entry>::new),
        commands: signal(cx, Vec::<String>::new),
        input: signal(cx, String::new),
        busy: signal(cx, || false),
        hint: signal(cx, String::new),
        theory: signal(cx, || 0usize),
    };
    let tab = signal(cx, || 0usize);
    let playground_mode = signal(cx, || false);
    let sidebar = signal(cx, || false);

    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                head_tags()
                <link rel="stylesheet" href=(asset!("assets/tailwind.css"))>
                <script src=(asset!("assets/site.js")) defer=""></script>
                topcoat::runtime::script()
                topcoat::dev::script()
            </head>
            <body>
                <div
                    class="h-[100dvh] flex flex-col bg-[#0d0d0e] text-white overflow-hidden"
                >
                    progress_bar(exercise: state.exercise.clone())
                    header(playground_mode: &playground_mode, sidebar: &sidebar)
                    <div class="md:hidden flex flex-shrink-0 border-b border-[#202126]">
                        <button
                            :class=$(if tab.get() == 0 {
                                if playground_mode.get() { TAB_IDLE } else { TAB_ACTIVE }
                            } else {
                                TAB_IDLE
                            })
                            @click=$(|_e: Event| {
                                tab.set(0);
                                playground_mode.set(false)
                            })
                        >
                            "Learn"
                        </button>
                        <button
                            :class=$(if tab.get() == 1 { TAB_ACTIVE } else { TAB_IDLE })
                            @click=$(|_e: Event| tab.set(1))
                        >
                            "Terminal"
                        </button>
                        <button
                            :class=$(if tab.get() == 0 {
                                if playground_mode.get() { TAB_ACTIVE } else { TAB_IDLE }
                            } else {
                                TAB_IDLE
                            })
                            @click=$(|_e: Event| {
                                tab.set(0);
                                playground_mode.set(true)
                            })
                        >
                            "Playground"
                        </button>
                    </div>
                    <div class="flex-1 flex min-h-0">
                        <div
                            :class=$(if sidebar.get() {
                                "hidden md:flex md:flex-col w-56 border-r border-[#202126] bg-[#141416] overflow-y-auto shrink-0"
                            } else {
                                "hidden"
                            })
                        >
                            outline(
                                exercise: state.exercise.clone(),
                                step: state.step.clone()
                            )
                        </div>
                        <div class="flex-1 flex flex-col md:flex-row min-h-0">
                            <div
                                :class=$(if tab.get() == 1 {
                                    "flex-1 flex flex-col min-h-0 md:flex"
                                } else {
                                    "hidden md:flex md:flex-1 md:flex-col md:min-h-0"
                                })
                            >
                                terminal(state: &state)
                            </div>
                            <div
                                :class=$(if tab.get() == 0 {
                                    "flex-1 flex flex-col min-h-0 md:flex md:w-[420px] md:max-w-[420px] md:shrink-0 md:flex-none md:border-l md:border-[#202126]"
                                } else {
                                    "hidden md:flex md:w-[420px] md:max-w-[420px] md:shrink-0 md:flex-none md:flex-col md:min-h-0 md:border-l md:border-[#202126]"
                                })
                            >
                                <div
                                    :class=$(if playground_mode.get() {
                                        "flex flex-col h-full"
                                    } else {
                                        "hidden"
                                    })
                                >
                                    playground(session: &state.session)
                                </div>
                                <div
                                    :class=$(if playground_mode.get() {
                                        "hidden"
                                    } else {
                                        "flex flex-col h-full min-h-0"
                                    })
                                >
                                    instructions(state: &state)
                                </div>
                            </div>
                        </div>
                    </div>
                    <section class="sr-only">
                        <h1>"Learn Rust Programming with Try Rust"</h1>
                        <p>
                            "Try Rust is a free, browser-based interactive tutorial to help you learn Rust programming."
                        </p>
                    </section>
                </div>
            </body>
        </html>
    })
}

#[component]
async fn head_tags(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1.0">
        <title>"Try Rust - Interactive Rust Tutorial | Learn Rust Online"</title>
        <meta
            name="description"
            content="Learn Rust online with Try Rust — a free, interactive Rust tutorial in your browser. Write and run Rust code instantly with no setup required."
        >
        <meta
            name="keywords"
            content="rust tutorial, learn rust, try rust online, rust programming, beginner rust course, rust exercises, interactive rust, rust playground"
        >
        <meta name="author" content="rust-dd">
        <meta name="robots" content="index, follow">
        <meta property="og:title" content="Try Rust - Learn Rust in Your Browser">
        <meta
            property="og:description"
            content="Free interactive Rust programming course. Run Rust code in your browser and learn step by step."
        >
        <meta property="og:type" content="website">
        <meta property="og:url" content="https://tryrust.org">
        <meta property="og:site_name" content="Try Rust">
        <meta name="twitter:card" content="summary_large_image">
        <meta name="twitter:title" content="Try Rust - Interactive Rust Tutorial">
        <meta
            name="twitter:description"
            content="Learn Rust online for free. Interactive browser-based tutorial with real compilation."
        >
        <link rel="canonical" href="https://tryrust.org">
        <link rel="icon" href="/favicon.ico" type="image/x-icon">
    })
}

#[component]
async fn header(cx: &Cx, playground_mode: &Signal<bool>, sidebar: &Signal<bool>) -> Result<impl View> {
    Ok(view! {
        <header
            class="flex items-center justify-between px-4 py-2 border-b border-[#202126] flex-shrink-0"
        >
            <div class="flex items-center gap-3">
                <button
                    class="hidden md:flex w-7 h-7 items-center justify-center rounded-md hover:bg-white/[0.06] transition-colors text-zinc-500 hover:text-zinc-300"
                    aria-label="Course outline"
                    @click=$(|_e: Event| sidebar.toggle())
                >
                    <svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor">
                        <path
                            d="M1 2.75A.75.75 0 011.75 2h12.5a.75.75 0 010 1.5H1.75A.75.75 0 011 2.75zm0 5A.75.75 0 011.75 7h12.5a.75.75 0 010 1.5H1.75A.75.75 0 011 7.75zM1.75 12a.75.75 0 000 1.5h12.5a.75.75 0 000-1.5H1.75z"
                        ></path>
                    </svg>
                </button>
                <img src="/rust_color.png" width="24" height="24" alt="Rust logo">
                <span class="text-sm font-semibold text-zinc-300">"Try Rust"</span>
                <div
                    class="hidden md:flex items-center ml-1 bg-[#202126] rounded-md p-0.5"
                >
                    <button
                        :class=$(if playground_mode.get() {
                            MODE_IDLE
                        } else {
                            MODE_ACTIVE
                        })
                        @click=$(|_e: Event| playground_mode.set(false))
                    >
                        "Exercises"
                    </button>
                    <button
                        :class=$(if playground_mode.get() {
                            MODE_ACTIVE
                        } else {
                            MODE_IDLE
                        })
                        @click=$(|_e: Event| playground_mode.set(true))
                    >
                        "Playground"
                    </button>
                </div>
            </div>
            <div class="flex items-center gap-2">
                <a
                    href="https://github.com/rust-dd/tryrust.org"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="w-7 h-7 flex items-center justify-center rounded-md hover:bg-white/[0.06] transition-colors text-zinc-500 hover:text-zinc-300"
                    aria-label="GitHub"
                >
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor">
                        <path
                            d="M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"
                        ></path>
                    </svg>
                </a>
            </div>
        </header>
    })
}
