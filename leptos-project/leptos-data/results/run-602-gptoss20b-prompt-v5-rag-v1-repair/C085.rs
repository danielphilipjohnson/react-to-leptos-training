use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let items = vec!["Banana", "apple", "Cherry", "date"];
    let items_len = items.len();
    let items_clone = items.clone();
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);
    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let mut v: Vec<&str> = items_clone
            .iter()
            .filter(|i| i.to_lowercase().contains(&q))
            .map(|i| *i)
            .collect();
        v.sort_by(|a, b| {
            if asc.get() {
                a.cmp(b)
            } else {
                b.cmp(a)
            }
        });
        v
    });

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="Filter"
                       prop:value=move || query.get()
                       on:input=move |ev| set_query.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| set_asc.update(|a| *a = !*a)>
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || format!("{} of {}", visible.get().len(), items_len)}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For each=move || visible.get()
                     key=|i| i.to_string()
                     children=move |i| view! { <li>{i}</li> } />
            </ul>
        </div>
    }
}