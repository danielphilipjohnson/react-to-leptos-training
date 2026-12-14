use leptos::prelude::*;
use std::time::Duration;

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
        let handle = set_timeout(
            move || {
                let data = vec![
                    format!("Result for {}", q),
                    format!("Another result for {}", q),
                ];
                set_loading.set(false);
                set_results.set(data);
            },
            Duration::from_millis(500),
        );
        on_cleanup(move || handle.expect("timeout").clear());
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show when=move || loading.get()>
                <p class="mt-2 text-slate-500">"Searching..."</p>
            </Show>
            <Show when=move || !loading.get() && results.get().is_empty() && !query.get().is_empty()>
                <p class="mt-2 text-slate-500">"No results"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || results.get()
                     key=|r| r.clone()
                     children=move |r| view! { <li>{r}</li> } />
            </ul>
        </div>
    }
}