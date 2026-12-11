```rust
use leptos::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = create_signal("leptos".to_string());
    let (results, set_results) = create_signal::<Option<Vec<String>>>(None);

    on_cleanup(move || {
        // Cleanup logic if needed
    });

    create_effect(move |_| {
        let query = query.get();
        let mut cancelled = false;
        set_results.set(None);
        let fetch_url = format!("/api/search?q={}", query);
        let fetch = async move {
            let response = reqwasm::http::Request::get(&fetch_url)
                .send()
                .await
                .unwrap();
            let data: Vec<String> = response.json().await.unwrap();
            if !cancelled {
                set_results.set(Some(data));
            }
        };
        spawn_local(fetch);
        move || {
            cancelled = true;
        }
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                value=query.get()
                on:input=move |ev| {
                    let target = event_target::<HtmlInputElement>(&ev);
                    set_query.set(target.value());
                }
            />
            {move || match results.get() {
                None => view! { <p class="mt-2 text-slate-500">"Loading..."</p> },
                Some(data) => view! { <ul class="mt-2 list-disc pl-5 text-slate-700">
                    {data.iter().map(|r| view! { <li key=r>{r}</li> }).collect::<Vec<_>>()}
                </ul> },
            }}
        </div>
    }
}
```