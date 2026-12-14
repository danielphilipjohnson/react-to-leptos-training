use leptos::prelude::*;

struct SearchState {
    loading: bool,
    results: Vec<String>,
}

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = signal(SearchState { loading: false, results: vec![] });

    Effect::new(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_state.set(SearchState { loading: false, results: vec![] });
            return;
        }
        set_state.set(SearchState { loading: true, results: vec![] });
        let query_clone = q.clone();
        spawn_local(async move {
            let data = dummy_fetch(query_clone).await;
            set_state.set(SearchState { loading: false, results: data });
        });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show
                when=move || state.get().loading
                fallback=|| view! {}
            >
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show
                when=move || !state.get().loading && state.get().results.is_empty() && !query.get().is_empty()
                fallback=|| view! {}
            >
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For
                    each=move || state.get().results.clone()
                    key=|r| r.clone()
                    children=move |r| view! { <li>{r}</li> }
                />
            </ul>
        </div>
    }
}

async fn dummy_fetch(_q: String) -> Vec<String> {
    // Placeholder for actual fetch logic
    vec!["Result 1".to_string(), "Result 2".to_string()]
}