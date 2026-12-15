use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal::<Option<Vec<String>>>(None);

    let query_clone = query.clone();
    let set_results_clone = set_results.clone();
    let results_clone = results.clone();

    let _ = AsyncDerived::new_unsync(move || {
        let q = query_clone.get();
        async move {
            set_results_clone.set(None);
            // synthetic fetch
            if q.is_empty() {
                None
            } else {
                Some(vec![format!("{} result A", q), format!("{} result B", q)])
            }
        }
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show
                when=move || results_clone.get().is_none()
                fallback=move || view! { <p class="mt-2 text-slate-500">"Loading..."</p> }
            >
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For
                        each=move || results_clone.get().unwrap_or_default()
                        key=|r| r.clone()
                        children=move |r| view! { <li>{r}</li> }
                    />
                </ul>
            </Show>
        </div>
    }
}