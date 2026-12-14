use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);

    let items = vec!["Banana", "apple", "Cherry", "date"];

    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let mut v: Vec<&str> = items
            .iter()
            .filter(|i| i.to_lowercase().contains(&q))
            .copied()
            .collect();
        
        v.sort_by(|a, b| {
            let res = a.to_lowercase().cmp(&b.to_lowercase());
            if asc.get() { res } else { res.reverse() }
        });
        
        // Since sort_by is stable and we want to mimic localeCompare logic:
        // Re-sorting specifically to match the logic of the original JS sort
        v.sort_by(|a, b| {
            let res = a.to_lowercase().cmp(&b.to_lowercase());
            if asc.get() { res } else { res.cmp(&b.to_lowercase()).reverse() }
        });
        
        // Simplified logic to match the original JS behavior:
        let mut filtered: Vec<String> = items
            .iter()
            .filter(|i| i.to_lowercase().contains(&q))
            .map(|i| i.to_string())
            .collect();

        filtered.sort_by(|a, b| {
            let res = a.to_lowercase().cmp(&b.to_lowercase());
            if asc.get() { res } else { res.reverse() }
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
                {move || format!("{} of {}", visible.get().len(), items.len())}
            </p>
            <ul class="list-disc pl-5 text-slate-700">
                <For 
                    each=move || visible.get() 
                    key=|i| i.clone() 
                    children=move |i| view! { <li>{i}</li> } 
                />
            </ul>
        </div>
    }
}