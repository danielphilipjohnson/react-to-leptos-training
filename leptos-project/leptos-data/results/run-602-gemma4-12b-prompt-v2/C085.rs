use leptos::prelude::*;

const ITEMS: [&str; 4] = ["Banana", "apple", "Cherry", "date"];

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);

    let visible = move || {
        let q = query.get().to_lowercase();
        let mut filtered: Vec<&str> = ITEMS
            .iter()
            .filter(|&&i| i.to_lowercase().contains(&q))
            .copied()
            .collect();

        if asc.get() {
            filtered.sort();
        } else {
            filtered.sort_by(|a, b| b.cmp(a));
        }
        filtered
    };

    let on_input = move |ev: leptos::ev::SubmitEvent| {
        let input = event_target::<leptos::html::Input>().unwrap();
        set_query(input.value());
    };

    let on_click = move |_| {
        set_asc(!asc.get());
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    on:input=on_input
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=on_click
                >
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || visible().len()} of {ITEMS.len()}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For
                    each=move || visible()
                    key=|i| i.to_string()
                    children=|i| {
                        view! { <li>{i}</li> }
                    }
                />
            </ul>
        </div>
    }
}