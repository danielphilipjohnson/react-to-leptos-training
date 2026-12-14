use leptos::prelude::*;
use std::cell::Cell;

async fn fetch_data(q: String) -> Vec<String> {
    // Placeholder for actual fetch logic
    vec![format!("{}-1", q), format!("{}-2", q)]
}

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (loading, set_loading) = signal(false);
    let (results, set_results) = signal(Vec::<String>::new());

    Effect::new(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_loading.set(false);
            set_results.set(Vec::new());
            return;
        }
        set_loading.set(true);
        set_results.set(Vec::new());
        let cancelled = Cell::new(false);
        let set_loading_c = set_loading.clone();
        let set_results_c = set_results.clone();
        spawn_local(async move {
            let data = fetch_data(q).await;
            if !cancelled.get() {
                set_loading_c.set(false);
                set_results_c.set(data);
            }
        });
        move || {
            cancelled.set(true);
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
            <Show when=move || loading.get() fallback=|| view! {}>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || !loading.get() && results.get().is_empty() && !query.get().is_empty() fallback=|| view! {}>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || results.get()
                     key=|r| r.clone()
                     children=move |r| view! { <li>{r}</li> } />
            </ul>
        </div>
    }
}