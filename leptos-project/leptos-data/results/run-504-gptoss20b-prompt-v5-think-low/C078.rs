use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn IntervalTimer() -> impl IntoView {
    let (seconds, set_seconds) = signal(0);
    let (running, set_running) = signal(false);

    let set_seconds_clone = set_seconds.clone();
    let set_running_clone = set_running.clone();

    Effect::new(move |_| {
        if !running.get() {
            return;
        }
        let handle = set_interval(
            move || {
                set_seconds_clone.update(|s| *s += 1);
            },
            Duration::from_secs(1),
        );
        move || {
            handle.clear();
        }
    });

    view! {
        <div class="flex items-center gap-2">
            <span class="w-12 text-slate-900">{move || format!("{}s", seconds.get())}</span>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    set_running.update(|r| *r = !*r);
                }
            >
                {move || if running.get() { "Stop" } else { "Start" }}
            </button>
            <button
                class="rounded bg-slate-200 px-3 py-1.5"
                on:click=move |_| {
                    set_seconds.set(0);
                }
            >
                "Reset"
            </button>
        </div>
    }
}