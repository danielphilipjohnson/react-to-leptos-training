use leptos::prelude::*;
use gloo::net::http::Request;
use serde::Deserialize;

#[derive(Deserialize)]
struct SearchResponse(Vec<String>);

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal::<Option<Vec<String>>>(None);

    create_effect(move |_| {
        let cancelled = use_mut_ref(|| false);
        let current_query = query();
        let set_results = set_results.clone();

        spawn_local(async move {
            set_results.set(None);
            let res = Request::get(&format!("/api/search?q={}", current_query))
                .send()
                .await;
            if let Ok(resp) = res {
                if !*cancelled.borrow() {
                    let data: Vec<String> = resp
                        .json()
                        .await
                        .unwrap_or_else(|_| Vec::new());
                    set_results.set(Some(data));
                }
            }
        });

        move || {
            *cancelled.borrow_mut() = true;
        }
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                value=query
                on:input=move |ev| {
                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                    set_query.set(input.value());
                }
            />
            {move || {
                if results() == None {
                    view! { <p class="mt-2 text-slate-500">"Loading..."</p> }
                } else {
                    view! {
                        <ul class="mt-2 list-disc pl-5 text-slate-700">
                            {results()
                                .unwrap_or_default()
                                .into_iter()
                                .map(|r| view! { <li key=r>{r}</li> })
                                .collect::<Vec<_>>()}
                        </ul>
                    }
                }
            }}
        </div>
    }
}