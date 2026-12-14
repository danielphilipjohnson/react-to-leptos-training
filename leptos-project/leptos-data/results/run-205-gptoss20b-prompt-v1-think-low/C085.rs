use leptos::*;
use leptos::ev::InputEvent;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let items = vec!["Banana", "apple", "Cherry", "date"];

    let (query, set_query) = create_signal(String::new());
    let (asc, set_asc) = create_signal(true);

    let visible = create_memo(move |_| {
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
    });

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    value={query}
                    on_input=move |ev: InputEvent| {
                        let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                        set_query(input.value());
                    }
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on_click=move |_| set_asc.update(|a| *a = !*a)
                >
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || format!("{} of {}", visible.get().len(), items.len())}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                {move || visible.get().into_iter().map(|i| {
                    view! { <li key={i}>{i}</li> }
                }).collect::<Vec<_>>()}
            </ul>
        </div>
    }
}