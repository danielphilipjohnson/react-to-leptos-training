use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let query = create_signal(String::new());
    let (loading, set_loading) = create_signal(false);
    let (results, set_results) = create_signal(Vec::<String>::new());

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move { if q.is_empty() { Vec::<String>::new() } else { vec![format!("{q} result A"), format!("{q} result B")] } }
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                value=query.get()
                on:input=move |ev| query.set(event_target_value(&ev))
            />
            <Show when=move || results.get().is_none() fallback=move || view! { <p class="mt-2 text-slate-500">Searching...</p> }>
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For each=move || results.get().unwrap_or_default() key=|r| r.clone() children=move |r| view! { <li>{r}</li> } />
                </ul>
            </Show>
            <Show when=move || results.get().map(|r| r.is_empty()).unwrap_or(false) && !query.get().is_empty() fallback=move || view! { <p class="mt-2 text-slate-500">No results</p> } />
        </div>
    }
}