use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            // Simulate an API call that returns a list containing the query string
            vec![q]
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
            <Show when=move || results.get().is_none() fallback=|| view! {
                <p class="mt-2 text-slate-500">"Loading..."</p>
            }>
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    {move || {
                        let data = results.get().unwrap_or_default();
                        data.into_iter().map(|r| view! { <li>{r}</li> }).collect::<Vec<_>>()
                    }}
                </ul>
            </Show>
        </div>
    }
}