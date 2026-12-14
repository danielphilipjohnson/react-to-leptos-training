use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = create_resource(query, move |query| {
        if query.is_empty() {
            return async { Ok::<_, ()>(Vec::new()) };
        }
        let query = query.clone();
        async move {
            let response = reqwasm::http::Request::get(&format!("/api/search?q={}", query))
                .send()
                .await?;
            let data: Vec<String> = response.json().await?;
            Ok(data)
        }
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            {move || if state.loading() {
                view! { <p class="mt-2 text-slate-500">Searching...</p> }
            } else if state.get().is_empty() && !query.get().is_empty() {
                view! { <p class="mt-2 text-slate-500">No results</p> }
            } else {
                view! { <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For each=move || state.get() key=|r| r.clone() children=move |r| view! { <li>{r}</li> } />
                </ul> }
            }}
        </div>
    }
}