```rust
use leptos::*;

#[component]
fn SearchResults(cx: Scope) -> Element {
    let (query, set_query) = create_signal(cx, String::new());
    let (state, set_state) = create_signal(cx, SearchState {
        loading: false,
        results: vec![],
    });

    create_effect(cx, move |_| {
        if query.get().is_empty() {
            set_state.set(SearchState {
                loading: false,
                results: vec![],
            });
            return;
        }

        let query = query.get().clone();
        let set_state = set_state.clone();
        let cancelled = create_rw_signal(cx, false);

        set_state.set(SearchState {
            loading: true,
            results: vec![],
        });

        spawn_local(async move {
            if cancelled.get() {
                return;
            }

            let response = reqwasm::http::Request::get(&format!("/api/search?q={}", query))
                .send()
                .await
                .unwrap()
                .json::<Vec<String>>()
                .await
                .unwrap();

            if !cancelled.get() {
                set_state.set(SearchState {
                    loading: false,
                    results: response,
                });
            }
        });

        move || {
            cancelled.set(true);
        }
    });

    view! { cx,
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                value=query.get()
                on:input=move |ev| {
                    set_query.set(event_target_value(&ev));
                }
            />
            {move || if state.get().loading {
                view! { cx, <p class="mt-2 text-slate-500">"Searching..."</p> }
            } else if state.get().results.is_empty() && !query.get().is_empty() {
                view! { cx, <p class="mt-2 text-slate-500">"No results"</p> }
            } else {
                view! { cx, <ul class="mt-2 list-disc pl-5 text-slate-700">
                    {move || state.get().results.iter().map(|r| view! { cx, <li key=r>{r}</li> }).collect::<Vec<_>>()}
                </ul> }
            }}
        </div>
    }
}

struct SearchState {
    loading: bool,
    results: Vec<String>,
}
```