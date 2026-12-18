```rust
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn SearchResults(query: RwSignal<String>, set_query: WriteSignal<String>) -> impl IntoView {
    let (loading, set_loading) = signal(false);
    let (results, set_results) = signal(Vec::<String>::new());

    Effect::new(move |_| {
        if query.get().is_empty() {
            set_loading.set(false);
            set_results.set(Vec::new());
            return;
        }

        set_loading.set(true);
        set_results.set(Vec::new());

        let query_clone = query.get();
        let handle = set_interval(
            move || {
                if query_clone == query.get() {
                    set_loading.set(false);
                    set_results.set(vec![format!("{} result A", query_clone), format!("{} result B", query_clone)]);
                }
            },
            Duration::from_secs(1),
        );

        on_cleanup(move || handle.clear());
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                value=query
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || loading.get() fallback=move || view! { <p class="mt-2 text-slate-500">"Searching..."</p> }>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || results.get().is_empty() && !query.get().is_empty() fallback=move || view! { <p class="mt-2 text-slate-500">"No results"</p> }>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || results.get() key=|r| r.clone() children=move |r| view! { <li>{r}</li> } />
            </ul>
        </div>
    }
}
```