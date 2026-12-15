use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = signal((false, Vec::<String>::new()));

    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            if q.is_empty() {
                (false, Vec::<String>::new())
            } else {
                // synthetic fetch
                let data = vec![
                    format!("{} result A", q),
                    format!("{} result B", q),
                ];
                (false, data)
            }
        }
    });

    Effect::new(move |_| {
        let opt = results.get();
        match opt {
            Some((loading, res)) => set_state.set((loading, res)),
            None => set_state.set((false, Vec::new())),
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
            <Show when=move || state.get().0>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show
                when=move || !state.get().0 && state.get().1.is_empty() && !query.get().is_empty()
            >
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For
                    each=move || state.get().1.clone()
                    key=|r| r.clone()
                    children=move |r| view! { <li>{r}</li> }
                />
            </ul>
        </div>
    }
}