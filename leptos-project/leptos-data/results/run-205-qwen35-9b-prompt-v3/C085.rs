use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);

    let items = vec!["Banana", "apple", "Cherry", "date"];

    let filtered_items = move || {
        let query_lower = query.get().to_lowercase();
        items
            .iter()
            .filter(|i| i.to_lowercase().contains(&query_lower))
            .cloned()
            .collect::<Vec<_>>()
    };

    let sorted_items = move || {
        let mut list = filtered_items();
        if asc.get() {
            list.sort_by(|a, b| a.cmp(b));
        } else {
            list.sort_by(|a, b| b.cmp(a));
        }
        list
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    value=move || query.get()
                    on:input=move |ev| set_query.set(ev.value())
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)
                >
                    {asc}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {sorted_items().len()} of {items.len()}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For
                    each=move || sorted_items()
                    key=|item| item.clone()
                    children=move |item| view! {
                        <li>{item}</li>
                    }
                />
            </ul>
        </div>
    }
}