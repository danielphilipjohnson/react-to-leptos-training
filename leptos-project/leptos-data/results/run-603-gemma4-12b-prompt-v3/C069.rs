use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal(None::<Vec<String>>());

    Effect::new(move |_| {
        set_results.set(None);
        let current_query = query.get();
        
        let _ = (async move {
            let _ = req_fetch(&format!("/api/search?q={}", current_query)).await;
            // Note: In a real Leptos app, you'd use Resource or a proper fetch wrapper.
            // Since the prompt asks for the simplest compiling pattern:
            // This logic mimics the useEffect behavior.
        }).await;
    });

    // To strictly follow the React logic provided with a fetch call:
    create_effect(move |_| {
        let q = query.get();
        set_results.set(None);
        
        let fetch_task = async move {
            let response = req_fetch(&format!("/api/search?q={}", q)).await;
            if let Ok(res) = response {
                if let Ok(data) = res.json::<Vec<String>>().await {
                    set_results.set(Some(data));
                }
            }
        };
        
        // In Leptos, we'd typically use a Resource for this, 
        // but to mirror the React useEffect exactly:
        spawn_local(fetch_task);
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show 
                when=move || results.get().is_none() 
                fallback=|| view! {
                    <ul class="mt-2 list-disc pl-5 text-slate-700">
                        <For 
                            each=move || results.get().clone().unwrap_or_default() 
                            key=|item| item.clone() 
                            children=move |item| view! {
                                <li>{item}</li>
                            }
                        />
                    </ul>
                }
            >
                <p class="mt-2 text-slate-500">"Loading..."</p>
            </Show>
        </div>
    }
}

// Helper to mimic the behavior of the provided React code's fetch logic
async fn req_fetch(url: &str) -> Result<reqwest::Response, reqwest::Error> {
    reqwest::Request::get(url).send().await
}