use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);

    let items = read(|| vec!["Banana", "apple", "Cherry", "date"]);

    let filtered_items = move || {
        let q = query.get();
        let asc = asc.get();
        let mut result: Vec<&str> = items().iter().filter(|i| i.to_lowercase().contains(&q.to_lowercase())).collect();
        if asc {
            result.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
        } else {
            result.sort_by(|a, b| b.to_lowercase().cmp(&a.to_lowercase()));
        }
        result
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    value=move || query.get()
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)
                >
                    {asc}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {filtered_items().len()} of {items().len()}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For each=move || filtered_items() key=|item| item children=move |item| view! {
                    <li>{item}</li>
                } />
            </ul>
        </div>
    }
}