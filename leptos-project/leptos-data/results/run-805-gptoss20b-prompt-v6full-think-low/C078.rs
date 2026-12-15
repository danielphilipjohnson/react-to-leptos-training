use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn IntervalTimer() -> impl IntoView {
    let (seconds, set_seconds) = signal(0);
    let (running, set_running) = signal(false);

    let running_clone = running.clone();
    Effect::new(move |_| {
        if !running_clone.get() {
            return;
        }
        let id = set_interval(
            move || {
                set_seconds.update(|s| *s += 1);
            },
            Duration::from_secs(1),
        );
        on_cleanup(move || {
            id.clear();
        });
    });

    let running_toggle = running.clone();
    let running_toggle2 = running.clone();
    let reset_seconds = set_seconds.clone();

    view! {
        <div class="flex items-center gap-2">
            <span class="w-12 text-slate-900">{move || format!("{}s", seconds.get())}</span>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    running_toggle.update(|r| *r = !r);
                }
            >
                {move || if running_toggle2.get() { "Stop" } else { "Start" }}
            </button>
            <button
                class="rounded bg-slate-200 px-3 py-1.5"
                on:click=move |_| {
                    reset_seconds.set(0);
                }
            >
                Reset
            </button>
        </div>
    }
}