use leptos::prelude::*;

#[component]
pub fn Dashboard() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (asc, set_asc) = signal(true);
    let items = vec!["alpha", "beta", "gamma", "delta"];
    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let mut v: Vec<String> = items
            .iter()
            .filter(|i| i.contains(&q))
            .map(|i| i.to_string())
            .collect();
        v.sort();
        if !asc.get() {
            v.reverse();
        }
        v
    });

    view! {
        <div class="w-64 rounded border border-slate-200 p-3">
            <div class="flex gap-2">
                <input class="w-full rounded border border-slate-300 px-2 py-1"
                       placeholder="Filter"
                       prop:value=move || query.get()
                       on:input=move |ev| set_query.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-2 py-1 text-white"
                        on:click=move |_| set_asc.update(|a| *a = !*a)>
                    {move || if asc.get() { "A-Z" } else { "Z-A" }}
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">{move || visible.get().len()} " items"</p>
            <ul class="mt-1 list-disc pl-5 text-slate-700">
                <For each=move || visible.get()
                     key=|i| i.clone()
                     children=move |i| view! { <li>{i}</li> } />
            </ul>
        </div>
    }
}
