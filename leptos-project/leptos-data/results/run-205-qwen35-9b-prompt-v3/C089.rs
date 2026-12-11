use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = signal({ loading: false, results: vec![] });

    Effect::new(move |_| {
        if query.get().is_empty() {
            set_state.set({ loading: false, results: vec![] });
            return;
        }
        set_state.set({ loading: true, results: vec![] });
        let query_clone = query.get().clone();
        fetch(format!("/api/search?q={}", query_clone))
            .then(|r| r.json())
            .then(move |data| {
                if !query.get() == query_clone {
                    return;
                }
                set_state.set({ loading: false, results: data });
            })
            .unwrap_or_else(|_| {
                // Handle fetch error gracefully
                set_state.set({ loading: false, results: vec![] });
            });
    })
    .ok();

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(target_value(&ev))
            />
            <Show when=move || state.get().loading fallback=|| view! {} >
                <p class="mt-2 text-slate-500">Searching...</p>
            </Show>
            <Show when=move || (!state.get().loading && state.get().results.is_empty() && !query.get().is_empty()) fallback=|| view! {} >
                <p class="mt-2 text-slate-500">No results</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || state.get().results key=|r| r.clone() children=move |r| view! {
                    <li>{r}</li>
                } />
            </ul>
        </div>
    }
}