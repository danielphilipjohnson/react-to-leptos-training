use leptos::prelude::*;
use gloo::net::http::Request;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

#[derive(Clone, PartialEq)]
struct State {
    loading: bool,
    results: Vec<String>,
}

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = signal(State { loading: false, results: vec![] });

    Effect::new(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_state.set(State { loading: false, results: vec![] });
            return move || {};
        }
        set_state.set(State { loading: true, results: vec![] });

        let cancelled = Arc::new(AtomicBool::new(false));
        let cancelled_clone = cancelled.clone();
        let set_state_clone = set_state.clone();
        spawn_local(async move {
            let resp = Request::get(&format!("/api/search?q={}", q))
                .send()
                .await
                .unwrap();
            let data: Vec<String> = resp.json().await.unwrap();
            if !cancelled_clone.load(Ordering::SeqCst) {
                set_state_clone.set(State { loading: false, results: data });
            }
        });

        move || {
            cancelled.store(true, Ordering::SeqCst);
        }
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
                <p class="mt-2 text-slate-500">Searching...</p>
            </Show>
            <Show when=move || !state.get().loading && state.get().results.is_empty() && !query.get().is_empty() fallback=|| view! {}>
                <p class="mt-2 text-slate-500">No results</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || state.get().results.clone() key=|item| item.clone() children=move |item| view! {
                    <li>{item}</li>
                } />
            </ul>
        </div>
    }
}