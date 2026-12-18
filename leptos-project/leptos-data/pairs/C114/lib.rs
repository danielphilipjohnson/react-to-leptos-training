use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn CountdownTimer() -> impl IntoView {
    let (seconds, set_seconds) = signal(10u32);
    let (running, set_running) = signal(true);

    Effect::new(move |_| {
        if !running.get() || seconds.get() == 0 {
            return;
        }
        if let Ok(handle) = set_interval(
            move || set_seconds.update(|s| *s = s.saturating_sub(1)),
            Duration::from_secs(1),
        ) {
            on_cleanup(move || handle.clear());
        }
    });

    view! {
        <div class="flex items-center gap-2">
            <span class="w-16 font-mono text-slate-900">
                {move || if seconds.get() > 0 { format!("{}s", seconds.get()) } else { "Done!".to_string() }}
            </span>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    disabled=move || seconds.get() == 0
                    on:click=move |_| set_running.update(|r| *r = !*r)>
                {move || if running.get() { "Pause" } else { "Resume" }}
            </button>
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    on:click=move |_| {
                        set_seconds.set(10);
                        set_running.set(true);
                    }>
                "Reset"
            </button>
        </div>
    }
}
