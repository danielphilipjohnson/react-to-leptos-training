use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn AutosaveIndicator() -> impl IntoView {
    let (text, set_text) = signal(String::new());
    let (saved, set_saved) = signal(true);

    Effect::new(move |_| {
        let t = text.get();
        if t.is_empty() {
            return;
        }
        set_saved.set(false);
        if let Ok(handle) = set_timeout(move || set_saved.set(true), Duration::from_millis(500)) {
            on_cleanup(move || handle.clear());
        }
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Type..."
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <p class="mt-1 text-sm text-slate-500">{move || if saved.get() { "Saved" } else { "Saving..." }}</p>
        </div>
    }
}
