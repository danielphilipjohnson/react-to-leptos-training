use leptos::prelude::*;

#[component]
pub fn MultiOpenAccordion() -> impl IntoView {
    let (open, set_open) = signal(vec![0usize]);
    let items: Vec<(usize, String)> = vec!["One", "Two", "Three"]
        .into_iter()
        .enumerate()
        .map(|(i, t)| (i, t.to_string()))
        .collect();

    view! {
        <div class="divide-y divide-slate-200 rounded border border-slate-200">
            <For each=move || items.clone()
                 key=|t| t.0
                 children=move |(i, t)| view! {
                     <div>
                         <button class="w-full px-4 py-2 text-left"
                                 on:click=move |_| set_open.update(|o| {
                                     if o.contains(&i) { o.retain(|x| *x != i); } else { o.push(i); }
                                 })>
                             {t.clone()}
                         </button>
                         <Show when=move || open.get().contains(&i)>
                             <p class="px-4 pb-3 text-slate-600">"Body " {t.clone()}</p>
                         </Show>
                     </div>
                 } />
        </div>
    }
}
