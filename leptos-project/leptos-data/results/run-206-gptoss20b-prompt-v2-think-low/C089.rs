use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (loading, set_loading) = signal(false);
    let (results, set_results) = signal(Vec::<String>::new());

    create_effect(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_loading.set(false);
            set_results.set(Vec::new());
            return;
        }
        set_loading.set(true);
        set_results.set(Vec::new());
        let set_loading = set_loading.clone();
        let set_results = set_results.clone();
        spawn_local(async move {
            let url = format!("/api/search?q={}", q);
            let resp = gloo::net::http::Request::get(&url).send().await;
            if let Ok(resp) = resp {
                if let Ok(data) = resp.json::<Vec<String>>().await {
                    set_loading.set(false);
                    set_results.set(data);
                }
            }
        });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                value={query}
                on:input=move |ev: leptos::ev::InputEvent| {
                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                    set_query.set(input.value());
                }
            />
            {move || {
                if loading.get() {
                    view! { <p class="mt-2 text-slate-500">"Searching..."</p> }
                } else if !results.get().is_empty() {
                    view! {}
                } else if !query.get().is_empty() {
                    view! { <p class="mt-2 text-slate-500">"No results"</p> }
                } else {
                    view! {}
                }
            }}
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                {move || {
                    results.get().iter().map(|r| {
                        view! { <li>{r}</li> }
                    }).collect::<Vec<_>>()
                }}
            </ul>
        </div>
    }
}