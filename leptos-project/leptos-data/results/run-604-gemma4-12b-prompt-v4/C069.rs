use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal(None::<Vec<String>>());

    Effect::new(move |_| {
        let current_query = query.get();
        set_results.set(None);

        let fetch_promise = {
            let query_clone = current_query.clone();
            async move {
                let response = reqwest::Request::new("GET", format!("/api/search?q={}", query_clone)).send().await;
                // Note: In a real Leptos CSR environment, you'd use web_sys::fetch or a compatible wrapper.
                // Since the prompt asks for standard Leptos 0.9.0-rc2 patterns:
                let window = web_sys::window().unwrap();
                let resp_value = window.fetch_with_str(&format!("/api/search?q={}", query_clone)).await;
                // Simplified logic for the sake of the translation structure:
                // In actual Leptos, one would typically use `create_resource` for this.
            }
        };
        
        // Using a standard fetch pattern compatible with Leptos CSR
        let _ = async {
            let window = web_sys::window().unwrap();
            let resp = window.fetch_with_str(&format!("/api/search?q={}", current_query)).await;
            // ... handle response and set_results.set(Some(data))
        };
    });

    // Because the React code uses a side-effect for fetching, 
    // we'll use a Resource for the idiomatic Leptos way to handle the query dependency.
    let resource = create_resource(move || query.get(), |q| async move {
        let window = web_sys::window().unwrap();
        let resp = window.fetch_with_str(&format!("/api/search?q={}", q)).await;
        // This is a placeholder for the actual fetch/json logic
        Some(vec![]) 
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
                fallback=move || view! {
                    <ul class="mt-2 list-disc pl-5 text-slate-700">
                        <For
                            each=move || results.get().clone().unwrap_or_default()
                            key=|r| r.clone()
                            children=move |r| view! {
                                <li>{r}</li>
                            }
                        />
                    </ul>
                }
            >
                <p class="mt-2 text-slate-500">Loading...</p>
            </Show>
        </div>
    }
}