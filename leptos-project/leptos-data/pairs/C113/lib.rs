use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn DelayedMessage() -> impl IntoView {
    let (visible, set_visible) = signal(false);
    let (skipped, set_skipped) = signal(false);

    Effect::new(move |_| {
        if skipped.get() {
            return;
        }
        if let Ok(handle) = set_timeout(move || set_visible.set(true), Duration::from_secs(3)) {
            on_cleanup(move || handle.clear());
        }
    });

    let show = Memo::new(move |_| visible.get() || skipped.get());

    view! {
        <div>
            <Show when=move || show.get()
                  fallback=move || view! { <p class="text-slate-500">"Loading..."</p> }>
                <p class="text-slate-700">"Hello! This message was delayed."</p>
            </Show>
            <Show when=move || !show.get()>
                <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| set_skipped.set(true)>
                    "Show now"
                </button>
            </Show>
        </div>
    }
}
