```rust
use leptos::*;

#[component]
pub fn FilterSortCount(cx: Scope) -> Element {
    let (query, set_query) = create_signal(cx, "".to_string());
    let (asc, set_asc) = create_signal(cx, true);

    let visible = create_memo(cx, move |_| {
        let query = query.get();
        let asc = asc.get();
        items
            .iter()
            .filter(|i| i.to_lowercase().contains(&query.to_lowercase()))
            .cloned()
            .collect::<Vec<_>>()
            .sort_by(|a, b| if asc { a.cmp(b) } else { b.cmp(a) });
        visible
    });

    view! { cx,
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Filter"
                    value=query.get()
                    on:input=move |ev| {
                        set_query.set(event_target_value(&ev));
                    }
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| {
                        set_asc.update(|a| !a);
                    }
                >
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || format!("{} of {}", visible.len(), items.len())}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                {move || visible.iter().map(|i| view! { cx, <li key=i>{i}</li> }).collect::<Vec<_>>()}
            </ul>
        </div>
    }
}

static items: Vec<&str> = vec!["Banana", "apple", "Cherry", "date"];
```