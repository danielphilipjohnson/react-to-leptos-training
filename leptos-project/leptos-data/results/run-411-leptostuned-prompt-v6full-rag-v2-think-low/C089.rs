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
            spawn_local(async move {
                let q = query.get();
                let res = fetch::<Vec<String>>(format!("/api/search?q={q}")).await;
                if !res.is_err() {
                    set_results.update(|r| *r = res.unwrap_or_default());
                }
                set_loading.set(false);
            });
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
                      {For::new(move |f| vec![0, 1, 2])
                           .key(|_| "result")
                           .each(move |_| results.get())
                           .fallback(|| view! { <li>"No results"</li> })
                           .children(move |r| view! { <li>{r}</li> })} </ul> }>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
        </div>
    }
}
