use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = create_signal("leptos".to_string());
    let (results, set_results) = create_signal::<Option<Vec<String>>>(None);

    Effect::new(move |_| {
        let query = query.get();
        let results = results.clone();
        let set_results = move |res: Option<Vec<String>>| {
            results.set(res);
        };

        let cancelled = RwSignal(false);
        let fetch_handle = move || {
            if cancelled.get() {
                return;
            }
            cancelled.set(true);
            set_results.set(None);
            // Simulating async fetch with a timeout for demonstration
            // In real Leptos 0.9, you would use Resource or a proper async pattern
            // For this translation, we'll simulate the effect behavior
            let query = query.get();
            let results = results.clone();
            let cancelled = cancelled.clone();

            // Simulating network delay
            use_future(move || {
                move || async move {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    if !cancelled.get() {
                        // Simulate fetching data based on query
                        let mock_data: Vec<String> = vec![
                            format!("Result for {}", query),
                            format!("Another result for {}", query),
                        ];
                        results.set(Some(mock_data));
                    }
                }
            });
        };

        fetch_handle();
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show
                when=move || results.get().is_none()
                fallback=|| {
                    view! {}
                }
            >
                <p class="mt-2 text-slate-500">Loading...</p>
            </Show>

            <Show
                when=move || results.get().is_some()
                fallback=|| {
                    view! {}
                }
            >
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For
                        each=move || results.get().unwrap_or_default()
                        key=|r| r.clone()
                        children=move |r| {
                            view! {
                                <li>{r}</li>
                            }
                        }
                    />
                </ul>
            </Show>
        </div>
    }
}