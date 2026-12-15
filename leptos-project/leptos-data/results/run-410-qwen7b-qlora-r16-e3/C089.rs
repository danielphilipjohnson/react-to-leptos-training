use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (loading, set_loading) = signal(false);
    let (results, set_results) = signal(Vec::<String>::new());

    Effect::new(move |_| {
        if query.get().is_empty() {
            set_loading.set(false);
            set_results.set(vec![]);
        } else {
            set_loading.set(true);
            set_results.set(vec![]);
            let query_c = query.get();
            let mut cancelled = false;
            let handle = spawn_local(async move {
                let response = reqwest::get(format!("/api/search?q={}", query_c))
                    .await
                    .ok()
                    .and_then(|r| r.json::<Vec<String>>().await.ok());
                handle.spawn_local(async move {
                    if !cancelled {
                        set_loading.set(false);
                        set_results.set(response.unwrap_or_default());
                    }
                });
            });
            on_cleanup(move || cancelled = true);
        }
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Search..."
                   prop:value=query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <Show when=move || loading.get() fallback=move || view! {}>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || !loading.get() && results.get().is_empty() && !query.get().is_empty()>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || results.get() key=|r| r.clone() children=move |r| view! { <li>{r}</li> } />
            </ul>
        </div>
    }
}
