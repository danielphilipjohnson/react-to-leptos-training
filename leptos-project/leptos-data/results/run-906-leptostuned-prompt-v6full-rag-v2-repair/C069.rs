use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let results = AsyncDerived::new_unsync(move || {
        let q = query.get();
        async move { if q.is_empty() { Vec::<String>::new() } else { vec![format!("{q} result A"), format!("{q} result B")] } }
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   prop:value=move || query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <Show when=move || results.get().is_none()>
                <p class="mt-2 text-slate-500">"Loading..."</p>
            </Show>
            <Show when=move || matches!(results.get(), Some(Err(_)))>
                <p class="mt-2 text-red-600">"Failed to load"</p>
            </Show>
            <Show when=move || results.get().map_or(false, |v| !v.is_empty())>
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For each=move || results.get().unwrap_or_default()
                         key=|r| r.clone()
                         children=move |r| view! { <li>{r}</li> } />
                </ul>
            </Show>
        </div>
    }
}