use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let items = vec!["Banana", "apple", "Cherry", "date"];
    let (query, set_query) = signal("");
    let (asc, set_asc) = signal(true);

    let visible = move || {
        let query_clone = query.get().to_lowercase();
        let asc_clone = asc.get();
        items
            .iter()
            .filter(|i| i.to_lowercase().contains(&query_clone))
            .cloned()
            .collect::<Vec<_>>()
            .sort_by(|a, b| if asc_clone { a.cmp(b) } else { b.cmp(a) });
        visible
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    value=query.get()
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)
                >
                    {move || if asc.get() { "A-Z" } else { "Z-A" }.to_string()}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || format!("{} of {}", visible().len(), items.len())}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For each=move || visible().iter() key=|i| *i children=move |i| view! { <li>{i}</li> } />
            </ul>
        </div>
    }
}