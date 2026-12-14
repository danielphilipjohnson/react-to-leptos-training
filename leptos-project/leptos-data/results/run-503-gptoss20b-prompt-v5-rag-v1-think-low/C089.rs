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
        let set_loading = set_loading.clone();
        let set_results = set_results.clone();
        spawn_local(async move {
            // Simulate an async fetch
            let data = vec![format!("Result for {}", q)];
            set_results.set(data);
            set_loading.set(false);
        });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search..."
                prop:value=move || query.get