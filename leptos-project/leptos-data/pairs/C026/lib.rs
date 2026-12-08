use leptos::prelude::*;

#[component]
pub fn SearchFilter() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let items = vec!["Apple", "Banana", "Cherry", "Date", "Elderberry"];
    let filtered = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        items
            .iter()
            .filter(|i| i.to_lowercase().contains(&q))
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Search..."
                   prop:value=move || query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || filtered.get()
                     key=|i| i.clone()
                     children=move |i| view! { <li>{i}</li> } />
            </ul>
        </div>
    }
}
