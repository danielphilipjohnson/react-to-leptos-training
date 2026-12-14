use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let items = vec!["Banana", "apple", "Cherry", "date"];
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);

    let visible = move || {
        items
            .iter()
            .filter(|i| i.to_lowercase().contains(query.get().to_lowercase().as_str()))
            .cloned()
            .collect::<Vec<_>>()
            .sort_by(|a, b| if asc.get() { a.cmp(b) } else { b.cmp(a) })
            .collect::<Vec<_>>()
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
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">{move || format!("{} of {}", visible().len(), items.len())}</p>
            <ul class="list-disc pl-5 text-slate-700">
                <For each=move || visible() key=|i| i.clone() children=move |i| view! { <li>{i}</li> } />
            </ul>
        </div>
    }
}