use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{RequestInit, Response};

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    #[derive(Clone, PartialEq)]
    struct State {
        loading: bool,
        results: Vec<String>,
    }
    let (state, set_state) = signal(State { loading: false, results: vec![] });

    Effect::new(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_state.set(State { loading: false, results: vec![] });
            return;
        }
        set_state.set(State { loading: true, results: vec![] });
        let set_state_clone = set_state.clone();
        let q_clone = q.clone();
        spawn_local(async move {
            let mut opts = RequestInit::new();
            opts.method("GET");
            let request = web_sys::Request::new_with_str_and_init(&format!("/api/search?q={}", q_clone), &opts).unwrap();
            let window = web_sys::window().unwrap();
            let resp_value = window.fetch_with_request(&request).await.unwrap();
            let resp: Response = resp_value.dyn_into().unwrap();
            let json_value = resp.json().await.unwrap();
            let array: js_sys::Array = json_value.into();
            let mut results = Vec::new();
            for i in 0..array.length() {
                let val = array.get(i);
                if let Some(s) = val.as_string() {
                    results.push(s);
                }
            }
            set_state_clone.set(State { loading: false, results });
        });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || state.get().loading fallback=|| view! {}>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || !state.get().loading && state.get().results.is_empty() && !query.get().is_empty() fallback=|| view! {}>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || state.get().results.clone() key=|item| item.clone() children=move |item| view! {
                    <li>{item}</li>
                }/>
            </ul>
        </div>
    }
}