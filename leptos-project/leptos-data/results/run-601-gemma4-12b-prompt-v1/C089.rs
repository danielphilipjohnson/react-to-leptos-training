```rust
use leptos::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = create_signal(String::new());
    let (loading, set_loading) = create_signal(false);
    let (results, set_results) = create_signal(Vec::<String>::new());

    create_effect(move |_| {
        let current_query = query.get();
        
        if current_query.is_empty() {
            set_loading.set(false);
            set_results.set(Vec::new());
            return;
        }

        set_loading.set(true);
        set_results.set(Vec::new());

        let query_clone = current_query.clone();
        let set_loading_inner = set_loading.clone();
        let set_results_inner = set_results.clone();

        spawn_local(async move {
            let response = reqwest::Request::new("GET", format!("/api/search?q={}", query_clone))
                .send()
                .await;

            match response {
                Ok(res) => {
                    if let Ok(data) = res.json::<Vec<String>>().await {
                        set_results_inner.set(data);
                        set_loading_inner.set(false);
                    }
                }
                Err(_) => {
                    set_loading_inner.set(false);
                }
            }
        });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                on:input=move |ev| {
                    set_query.set(event_target_value(&ev));
                }
            />
            {move || if loading.get() {
                view! { <p class="mt-2 text-slate-500">"Searching..."</p> }
            } else { view! { <p></p> } }}
            
            {move || {
                let q = query.get();
                let res = results.get();
                if !loading.get() && res.is_empty() && !q.is_empty() {
                    view! { <p class="mt-2 text-slate-500">"No results"</p> }
                } else {
                    view! { <p></p> }
                }
            }}

            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For
                    each=move || results.get()
                    key=|r| r.clone()
                    children=|r| view! { <li>{r}</li> }
                />
            </ul>
        </div>
    }
}
```