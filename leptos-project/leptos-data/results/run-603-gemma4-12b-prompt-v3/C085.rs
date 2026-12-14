use leptos::prelude::*;

const ITEMS: [&str; 4] = ["Banana", "apple", "Cherry", "date"];

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);

    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let mut filtered: Vec<&str> = ITEMS
            .iter()
            .filter(|&&i| i.to_lowercase().contains(&q))
            .copied()
            .collect();

        filtered.sort_by(|a, b| {
            if asc.get() {
                a.to_lowercase().cmp(&b.to_lowercase())
            } else {
                b.to_lowercase().cmp(&a.to_lowercase())
            }
        });
        filtered
    });

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    prop:value=move || query.get()
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)
                >
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || format!("{} of {}", visible.get().len(), ITEMS.len())}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For
                    each=move || visible.get()
                    key=|item| item.to_string()
                    children=move |item| view! {
                        <li>{item}</li>
                    }
                />
            </ul>
        </div>
    }
}