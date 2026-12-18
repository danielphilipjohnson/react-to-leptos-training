use leptos::prelude::*;

#[component]
pub fn SearchWithAbort() -> impl IntoView {
    let (query, set_query) = signal(String::new());

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                Vec::<String>::new()
            } else {
                vec![format!("{q} result A"), format!("{q} result B")]
            }
        }
    });

    let searching = Memo::new(move |_| {
        !query.get().is_empty() && results.get().is_none()
    });
    let show_empty = Memo::new(move |_| {
        !query.get().is_empty()
            && results.get().map(|r| r.is_empty()).unwrap_or(false)
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Search..."
                   prop:value=move || query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <Show when=move || searching.get()>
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
