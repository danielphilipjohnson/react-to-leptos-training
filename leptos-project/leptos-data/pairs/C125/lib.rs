use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn PollingStatus() -> impl IntoView {
    let (status, set_status) = signal("Connecting...".to_string());
    let (last_updated, set_last_updated) = signal(String::new());
    let (polling, set_polling) = signal(true);
    let (tick, set_tick) = signal(0u32);

    let fetch_result = AsyncDerived::new_unsync(move || {
        let _ = tick.get();
        async move {
            let statuses = ["Operational", "Degraded", "Maintenance"];
            let idx = (tick.get() as usize) % statuses.len();
            statuses[idx].to_string()
        }
    });

    Effect::new(move |_| {
        if let Some(s) = fetch_result.get() {
            set_status.set(s);
            set_last_updated.set(format!("tick {}", tick.get()));
        }
    });

    Effect::new(move |_| {
        if !polling.get() {
            return;
        }
        if let Ok(handle) = set_interval(
            move || set_tick.update(|t| *t += 1),
            Duration::from_secs(5),
        ) {
            on_cleanup(move || handle.clear());
        }
    });

    view! {
        <div>
            <p class="text-slate-700">
                "Status: " <span class="font-semibold">{status}</span>
            </p>
            <Show when=move || !last_updated.get().is_empty()>
                <p class="text-sm text-slate-500">"Last updated: " {last_updated}</p>
            </Show>
            <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_polling.update(|p| *p = !*p)>
                {move || if polling.get() { "Pause polling" } else { "Resume polling" }}
            </button>
        </div>
    }
}
