use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn SearchWithDebounce() -> impl IntoView {
    let (input, set_input) = signal(String::new());
    let (query, set_query) = signal(String::new());

    Effect::new(move |_| {
        let val = input.get();
        if let Ok(handle) = set_timeout(
            move || set_query.set(val.clone()),
            Duration::from_millis(500),
        ) {
            on_cleanup(move || handle.clear());
        }
    });

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                Vec::<String>::new()
            } else {
                vec![format!("{q} match A"), format!("{q} match B")]
            }
        }
    });

    let show_empty = Memo::new(move |_| {
        !query.get().is_empty()
            && results.get().map(|r| r.is_empty()).unwrap_or(false)
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Type to search..."
                   prop:value=move || input.get()
                   on:input=move |ev| set_input.set(event_target_value(&ev)) />
            <Show when=move || results.get().is_none() && !query.get().is_empty()>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || show_empty.get()>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || results.get().unwrap_or_default()
                     key=|r| r.clone()
                     children=move |r| view! { <li>{r}</li> } />
            </ul>
        </div>
    }
}
