use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            // Simulate an API call that returns a list of strings
            // In a real application, replace this with an actual fetch
            vec![format!("Result for {}", q)]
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
            {move || match results.get() {
                None => view! { <p class="mt-2 text-slate-500">"Loading..."</p> }.into_view(),
                Some(list) => view! {
                    <ul class="mt-2 list-disc pl-5 text-slate-700">
                        <For each=move || list.clone()
                             key=|r| r.clone()
                             children=move |r| view! { <li>{r}</li> } />
                    </ul>
                }.into_view(),
            }}
        </div>
    }
}