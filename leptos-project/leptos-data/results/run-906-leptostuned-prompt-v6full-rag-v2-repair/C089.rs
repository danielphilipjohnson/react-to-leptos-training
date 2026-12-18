use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (loading, set_loading) = signal(false);
    let (results, set_results) = signal(Vec::<String>::new());

    Effect::new(move |_| {
        if query.get().is_empty() {
            set_loading.set(false);
            set_results.set(vec![]);
        } else {
            set_loading.set(true);
            set_results.set(vec![]);
            let q_value = query.get();
            let results_value = AsyncDerived::new_unsync(move || {
                async move { if q_value.is_empty() { Vec::<String>::new() } else { vec![format!("{q_value} result A"), format!("{q_value} result B")] } }
            });
            set_results.update(|r| *r = results_value.get().unwrap_or_default());
        }
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   prop:value=move || query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <Show when=move || loading.get() fallback=move || view! { <p class="mt-2 text-slate-500">"Searching..."</p> }>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || results.get().is_empty() && !query.get().is_empty()
                  fallback=move || view! { <ul class="mt-2 list-disc pl-5 text-slate-700">
                      <For each=move || results.get().clone()
                           key=|r| r.clone()
                           children=move |r| view! { <li>{r}</li> } />
                  </ul> }>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
        </div>
    }
}