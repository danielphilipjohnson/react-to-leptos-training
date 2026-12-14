use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let items = vec!["Banana", "apple", "Cherry", "date"];
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);

    let visible = move || {
        let q = query.get().to_lowercase();
        let mut v: Vec<_> = items
            .iter()
            .filter(|i| i.to_lowercase().contains(&q))
            .cloned()
            .collect();
        v.sort_by(|a, b| {
            if asc.get() {
                a.to_lowercase().cmp(&b.to_lowercase())
            } else {
                b.to_lowercase().cmp(&a.to_lowercase())
            }
        });
        v
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    value={query}
                    on:input=move |ev| {
                        let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                        set_query.set(input.value());
                    }
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)
                >
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || format!("{} of {}", visible().len(), items.len())}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                {move || visible().into_iter().map(|i| {
                    view! { <li key={i}>{i}</li> }
                }).collect::<Vec<_>>()}
            </ul>
        </div>
    }
}