use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (loading, set_loading) = signal(false);
    let (results, set_results) = signal(Vec::<String>::new());

    create_effect(move |_| {
        let current_query = query.get();
        if current_query.is_empty() {
            set_loading.set(false);
            set_results.set(Vec::new());
            return;
        }

        set_loading.set(true);
        set_results.set(Vec::new());

        let fetch_promise = {
            let query_clone = current_query.clone();
            async move {
                let response = reqwest::Request::new("GET", format!("/api/search?q={}", query_clone)).send().await;
                // Note: In a real Leptos CSR app, you'd use leptos_router or a fetch wrapper. 
                // Since we are restricted to standard Rust/Leptos, we simulate the fetch logic.
                match response {
                    Ok(res) => {
                        let data: Vec<String> = res.json().await.unwrap_or_default();
                        (data, true)
                    }
                    Err(_) => (Vec::new(), false)
                }
            }
        };

        spawn_local(async move {
            let (data, success) = fetch_promise.await;
            set_results.set(data);
            set_loading.set(false);
        });
    });

    let on_input = move |ev: leptos::ev::SubmitEvent| {
        let input = event_target::<html::HTMLInputElement>().unwrap();
        set_query.set(input.value());
    };

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                on:input=move |ev| {
                    let input = event_target::<html::HTMLInputElement>().unwrap();
                    set_query.set(input.value());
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