use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (loading, set_loading) = signal(false);
    let (results, set_results) = signal(Vec::<String>::new());

    Effect::new(move |_| {
        let q = query.get();
        if q.is_empty() {
            set_loading.set(false);
            set_results.set(Vec::new());
            return;
        }

        set_loading.set(true);
        set_results.set(Vec::new());

        let q_clone = q.clone();
        let fetch_promise = {
            let q_inner = q_clone.clone();
            async move {
                let response = reqwest::Request::new("GET", format!("/api/search?q={}", q_inner)).send().await;
                // Note: In a real Leptos CSR environment, you'd use leptos::fetch or a similar helper.
                // Since we are restricted to standard patterns, we simulate the fetch logic.
                // For the sake of this translation, we assume a standard fetch-like behavior.
                match response {
                    Ok(res) => {
                        let data = res.json::<Vec<String>>().await;
                        if let Ok(data) = data {
                            set_results.set(data);
                            set_loading.set(false);
                        }
                    }
                    Err(_) => {
                        set_loading.set(false);
                    }
                }
            }
        };
        
        // In Leptos CSR, we'd typically use a Resource for this, 
        // but to mirror the useEffect logic exactly:
        spawn_local(fetch_promise);
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || loading.get() fallback=|| view! {
                <p class="mt-2 text-slate-500">"Searching..."</p>
            }>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show 
                when=move || !loading.get() && results.get().is_empty() && !query.get().is_empty() 
                fallback=|| view! { }
            >
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For
                    each=move || results.get()
                    key=|r| r.clone()
                    children=move |r| view! {
                        <li>{r}</li>
                    }
                />
            </ul>
        </div>
    }
}