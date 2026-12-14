use leptos::prelude::*;

#[derive(Clone)]
struct State {
    loading: bool,
    results: Vec<String>,
}

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (state, set_state) = signal(State {
        loading: false,
        results: Vec::new(),
    });

    Effect::new(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_state.set(State {
                loading: false,
                results: Vec::new(),
            });
            return;
        }
        let cancelled = std::rc::Rc::new(std::cell::RefCell::new(false));
        let cancelled_clone = cancelled.clone();
        set_state.set(State {
            loading: true,
            results: Vec::new(),
        });
        spawn_local(async move {
            let res = gloo::net::http::Request::get(&format!("/api/search?q={}", q))
                .send()
                .await;
            if *cancelled_clone.borrow() {
                return;
            }
            if let Ok(resp) = res {
                if let Ok(data) = resp.json::<Vec<String>>().await {
                    set_state.set(State {
                        loading: false,
                        results: data,
                    });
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
                placeholder="Search..."
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || state.get().loading>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show
                when=move || !state.get().loading && state.get().results.is_empty() && !query.get().is_empty()
                fallback=|| view! {}
            >
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || state.get().results.clone()
                     key=|r| r.clone()
                     children=move |r| view! { <li>{r}</li> } />
            </ul>
        </div>
    }
}