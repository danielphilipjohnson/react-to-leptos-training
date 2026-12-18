use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct Item {
    name: String,
    category: String,
}

#[component]
pub fn FilterableSearch() -> impl IntoView {
    let items = AsyncDerived::new_unsync(move || async move {
        vec![
            Item { name: "Apple".to_string(), category: "fruit".to_string() },
            Item { name: "Banana".to_string(), category: "fruit".to_string() },
            Item { name: "Carrot".to_string(), category: "vegetable".to_string() },
            Item { name: "Broccoli".to_string(), category: "vegetable".to_string() },
            Item { name: "Chicken".to_string(), category: "meat".to_string() },
        ]
    });

    let (filter, set_filter) = signal(String::new());
    let (category, set_category) = signal("all".to_string());

    let categories = Memo::new(move |_| {
        let mut cats = vec!["all".to_string()];
        if let Some(items) = items.get() {
            for item in items {
                if !cats.contains(&item.category) {
                    cats.push(item.category.clone());
                }
            }
        }
        cats
    });

    let filtered = Memo::new(move |_| {
        let f = filter.get().to_lowercase();
        let cat = category.get();
        items.get().map(|list| {
            list.into_iter().filter(|i| {
                let match_text = i.name.to_lowercase().contains(&f);
                let match_cat = cat == "all" || i.category == cat;
                match_text && match_cat
            }).collect::<Vec<_>>()
        }).unwrap_or_default()
    });

    let total = Memo::new(move |_| items.get().map(|v| v.len()).unwrap_or(0));

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="Filter by name..."
                       prop:value=move || filter.get()
                       on:input=move |ev| set_filter.set(event_target_value(&ev)) />
                <select class="rounded border border-slate-300 px-3 py-1.5"
                        on:change=move |ev| set_category.set(event_target_value(&ev))>
                    {move || categories.get().into_iter().map(|c| {
                        let c2 = c.clone();
                        let c3 = c.clone();
                        view! {
                            <option value=c.clone() selected=move || category.get() == c2>{c3}</option>
                        }
                    }).collect_view()}
                </select>
            </div>
            <p class="mt-2 text-slate-500">
                {move || filtered.get().len()} " of " {total}
            </p>
            <Show when=move || { let f = filtered.get(); let t = total.get(); f.is_empty() && t > 0 }>
                <p class="mt-2 text-slate-500">"No matching items"</p>
            </Show>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || filtered.get()
                     key=|i| i.name.clone()
                     children=move |i| view! {
                         <li>{i.name} <span class="text-slate-400">"(" {i.category} ")"</span></li>
                     } />
            </ul>
        </div>
    }
}
