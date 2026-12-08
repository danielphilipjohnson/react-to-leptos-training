use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn SessionClock() -> impl IntoView {
    let (seconds, set_seconds) = signal(0u32);

    Effect::new(move || {
        if let Ok(handle) =
            set_interval(move || set_seconds.update(|s| *s += 1), Duration::from_secs(1))
        {
            on_cleanup(move || handle.clear());
        }
    });

    view! {
        <span class="font-mono text-slate-900">
            {move || format!("{:02}:{:02}", seconds.get() / 60, seconds.get() % 60)}
        </span>
    }
}
