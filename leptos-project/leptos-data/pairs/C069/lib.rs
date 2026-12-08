use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move {
            vec![format!("{q} docs"), format!("{q} examples"), format!("{q} guide")]
        }
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Search"
                   prop:value=move || query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <Show when=move || results.get().is_none()
                  fallback=move || view! {
                      <ul class="mt-2 list-disc pl-5 text-slate-700">
                          <For each=move || results.get().unwrap_or_default()
                               key=|r| r.clone()
                               children=move |r| view! { <li>{r}</li> } />
                      </ul>
                  }>
                <p class="mt-2 text-slate-500">"Loading..."</p>
            </Show>
        </div>
    }
}
