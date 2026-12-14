```rust
use leptos::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = create_signal("leptos".to_string());
    let (results, set_results) = create_signal(None::<Vec<String>>());

    create_effect(move |_| {
        let current_query = query.get();
        set_results.set(None);

        let fetch_promise = {
            let query_clone = current_query.clone();
            async move {
                let response = reqwest::Request::new("GET", format!("/api/search?q={}", query_clone))
                    .send()
                    .await;
                
                if let Ok(res) = response {
                    if let Ok(data) = res.json::<Vec<String>>().await {
                        set_results.set(Some(data));
                    }
                }
            }
        };

        spawn_local(fetch_promise);
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                on:input=move |ev| {
                    set_query.set(event_target_value(&ev));
                }
            />
            {move || {
                match results.get() {
                    None => view! { <p class="mt-2 text-slate-500">"Loading..."</p> }.into_view(),
                    Some(data) => view! {
                        <ul class="mt-2 list-disc pl-5 text-slate-700">
                            <For
                                each=move || data.clone()
                                key=|r| r.clone()
                                children=|r| view! { <li>{r}</li> }
                            />
                        </ul>
                    }.into_view()
                }
            }}
        </div>
    }
}
```