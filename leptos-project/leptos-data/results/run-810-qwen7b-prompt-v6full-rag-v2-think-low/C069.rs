```rust
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal::<Option<Vec<String>>>(None);

    Effect::new(move |_| {
        let q = query.get();
        set_results.set(None);
        let handle = set_interval(move || {
            let q = q.clone();
            let results = results.clone();
            async move {
                if let Ok(response) = reqwest::get(format!("/api/search?q={q}")).await {
                    if let Ok(data) = response.json::<Vec<String>>().await {
                        results.update(|r| *r = Some(data));
                    }
                }
            }
        }, Duration::from_secs(1));
        on_cleanup(move || handle.clear());
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || results.get().is_none()>
                <p class="mt-2 text-slate-500">"Loading..."</p>
            </Show>
            <Show when=move || results.get().is_some()>
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For each=move || results.get().unwrap_or_default() key=|r| r.clone() children=move |r| view! { <li>{r}</li> } />
                </ul>
            </Show>
        </div>
    }
}
```