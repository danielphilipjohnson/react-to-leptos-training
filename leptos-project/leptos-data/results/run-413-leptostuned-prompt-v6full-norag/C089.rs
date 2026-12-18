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
            let q_clone = query.get();
            spawn_local(async move {
                // Simulate async fetch
                let simulated_data = vec![format!("{q_clone} result A"), format!("{q_clone} result B")];
                if !cancelled.get() {
                    set_loading.update(|l| *l = false);
                    set_results.set(simulated_data);
                }
            });
        }
    });

    let cancelled = Scope::new_local(|| signal(false)).0;
    on_cleanup(move || cancelled.set(true));

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || loading.get() fallback=move || view! { <p class="mt-2 text-slate-500">"Searching..."</p> }>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || !loading.get() && results.get().is_empty() && !query.get().is_empty()
                  fallback=move || view! { <ul class="mt-2 list-disc pl-5 text-slate-700">
                      {For::new(move |f| vec![0, 1])}
                          .key(|_| "placeholder")
                          .children(move |_| view! { <li>"No results"</li> })
                  </ul> }>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <Show when=move || !loading.get() && !results.get().is_empty()
                  fallback=move || view! { <ul class="mt-2 list-disc pl-5 text-slate-700">
                      {For::new(move |f| vec![0, 1])}
                          .key(|_| "placeholder")
                          .children(move |_| view! { <li>"Loading..."</li> })
                  </ul> }>
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    {For::new(move |f| results.get().clone())
                        .key(|r| r.clone())
                        .children(move |r| view! { <li>{r}</li> })}
                </ul>
            </Show>
        </div>
    }
}
