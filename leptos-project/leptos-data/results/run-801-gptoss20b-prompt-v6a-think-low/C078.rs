use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn IntervalTimer() -> impl IntoView {
    let (seconds, set_seconds) = signal(0);
    let (running, set_running) = signal(false);

    Effect::new(move |_| {
        if !running.get() {
            return;
        }
        let handle = set_interval(
            move || {
                set_seconds.update(|s| *s += 1);
            },
            Duration::from_secs(1),
        );
        on_cleanup(move || {
            handle.clear();
        });
    });

    view! {
        <div class="flex items-center gap-2">
            <span class="w-12 text-slate-900">{seconds} "s"</span>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    set_running.update(|r| *r = !*r);
                }
            >
                {move || if running.get() { "Stop" } else { "Start" }}
            </button>
            <button
                class="rounded bg-slate-200 px-3 py-5"
                on:click=move |_| {
                    set_seconds.set(0);
                }
            >
                "Reset"
            </button>
        </div>
    }
}