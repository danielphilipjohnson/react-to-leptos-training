```rust
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = signal({
        let loading = signal(false);
        let results = signal(vec![]);
        (loading, results)
    });

    let fetch_results = move || {
        let q = query.get();
        if q.is_empty() {
            set_state.update(|(loading, results)| {
                loading.set(false);
                results.set(vec![]);
            });
            return;
        }

        let loading = state.get().0.clone();
        let results = state.get().1.clone();
        loading.set(true);
        results.set(vec![]);

        let handle = spawn_local(async move {
            let response = reqwest::get(format!("/api/search?q={}", q)).await.unwrap();
            let data: Vec<String> = response.json().await.unwrap();
            if !cancelled {
                loading.set(false);
                results.set(data);
            }
        });

        on_cleanup(move || handle.abort());
    };

    let cancelled = signal(false);

    Effect::new(move |_| {
        if !cancelled.get() {
            fetch_results();
        }
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || state.get().0.get() fallback=move || view! { <p class="mt-2 text-slate-500">"Searching..."</p> }>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || state.get().1.get() key=|r| r.clone() children=move |r| view! { <li>{r}</li> } />
            </ul>
        </div>
    }
}
```