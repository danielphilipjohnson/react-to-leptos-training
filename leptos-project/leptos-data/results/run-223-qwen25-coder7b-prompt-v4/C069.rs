use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal::<Option<Vec<String>>>(None);

    let fetch_results = move || {
        let query = query.get();
        let set_results = set_results.clone();
        let cancelled = Rc::new(Cell::new(false));

        Effect::new(move |_| {
            let cancelled = cancelled.clone();
            let set_results = set_results.clone();
            let query = query.clone();

            async move {
                if cancelled.get() {
                    return;
                }

                let response = reqwasm::http::get(&format!("/api/search?q={}", query)).await;
                if let Ok(response) = response {
                    if let Ok(data) = response.json::<Vec<String>>().await {
                        if !cancelled.get() {
                            set_results.set(Some(data));
                        }
                    }
                }
            }
        });
    };

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || results.get().is_none() fallback=|| view! { <p class="mt-2 text-slate-500">Loading...</p> }>
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For each=move || results.get().unwrap_or_default() key=|r| r.clone() children=move |r| view! { <li>{r}</li> } />
                </ul>
            </Show>
        </div>
    }
}