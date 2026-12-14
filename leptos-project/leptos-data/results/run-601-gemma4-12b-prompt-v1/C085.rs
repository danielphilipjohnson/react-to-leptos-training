```rust
use leptos::*;

const ITEMS: &[&str] = &["Banana", "apple", "Cherry", "date"];

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let (query, set_query) = create_signal(String::new());
    let (asc, set_asc) = create_signal(true);

    let visible = move || {
        let q = query.get().to_lowercase();
        let is_asc = asc.get();
        
        let mut filtered: Vec<&str> = ITEMS
            .iter()
            .filter(|&&i| i.to_lowercase().contains(&q))
            .copied()
            .collect();

        filtered.sort_by(|a, b| {
            if is_asc {
                a.to_lowercase().cmp(&b.to_lowercase())
            } else {
                b.to_lowercase().cmp(&a.to_lowercase())
            }
        });
        filtered
    };

    let visible_list = create_memo(move |_| visible());

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    type="text"
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    on:input=move |ev| {
                        set_query.set(event_target_value(&ev));
                    }
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| {
                        set_asc.update(|a| *a = !*a);
                    }
                >
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || format!("{} of {}", visible_list.get().len(), ITEMS.len())}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For
                    each=move || visible_list.get().clone()
                    key=|i| i.to_string()
                    children=|i| view! {
                        <li>{i}</li>
                    }
                />
            </ul>
        </div>
    }
}
```