use leptos::*;
use leptos::ev::InputEvent;
use leptos::html::Input;
use leptos::logging::log;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
struct SearchResponse(Vec<String>);

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = create_signal(String::new());
    let (loading, set_loading) = create_signal(false);
    let (results, set_results) = create_signal(Vec::<String>::new());

    create_effect(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_loading(false);
            set_results(Vec::new());
            return;
        }

        set_loading(true);
        set_results(Vec::new());

        let q_clone = q.clone();
        spawn_local(async move {
            let url = format!("/api/search?q={}", q_clone);
            match fetch(url).await {
                Ok(resp) => {
                    if let Ok(json) = resp.json::<SearchResponse>().await {
                        set_loading(false);
                        set_results(json.0);
                    } else {
                        log!("Failed to parse JSON");
                        set_loading(false);
                    }
                }
                Err(err) => {
                    log!("Fetch error: {:?}", err);
                    set_loading(false);
                }
            }
        });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=query
                on:input=move |ev: InputEvent| {
                    let input: &Input = ev.target_unchecked_into();
                    set_query(input.value());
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
                        view! { <li key=r>{r}</li> }
                    }).collect::<Vec<_>>()
                }}
            </ul>
        </div>
    }
}