use leptos::prelude::*;
use gloo::net::http::Request;
use gloo::timers::future::sleep;
use serde::Deserialize;
use std::time::Duration;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal::<Option<Vec<String>>>(None);

    Effect::new(move |_| {
        let query_val = query.get();
        set_results.set(None);
        spawn_local(async move {
            let cancelled = std::rc::Rc::new(std::cell::Cell::new(false));
            let cancelled_clone = cancelled.clone();
            let fetch_future = async move {
                let url = format!("/api/search?q={}", query_val);
                let resp = Request::get(&url).send().await;
                if let Ok(resp) = resp {
                    let data: Vec<String> = resp.json().await.unwrap_or_default();
                    if !cancelled_clone.get() {
                        set_results.set(Some(data));
                    }
                }
            };
            let _ = fetch_future.await;
        });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            {move || match results.get() {
                None => view! { <p class="mt-2 text-slate-500">"Loading..."</p> }.into_view(),
                Some(list) => view! {
                    <ul class="mt-2 list-disc pl-5 text-slate-700">
                        <For each=move || list.clone()
                             key=|r| r.clone()
                             children=move |r| view! { <li>{r}</li> } />
                    </ul>
                }.into_view(),
            }}
        </div>
    }
}