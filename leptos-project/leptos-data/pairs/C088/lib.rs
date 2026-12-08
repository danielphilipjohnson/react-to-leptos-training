use leptos::prelude::*;

#[component]
pub fn SearchableSelect() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (chosen, set_chosen) = signal(String::new());
    let options = vec!["Apple", "Banana", "Cherry", "Date"];
    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        options
            .iter()
            .filter(|o| o.to_lowercase().contains(&q))
            .map(|o| o.to_string())
            .collect::<Vec<_>>()
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Search..."
                   prop:value=move || query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <ul class="mt-1">
                <For each=move || visible.get()
                     key=|o| o.clone()
                     children=move |o| {
                         let o_set = o.clone();
                         view! {
                             <li>
                                 <button class="block w-full px-2 py-1 text-left text-slate-700 hover:bg-slate-100"
                                         on:click=move |_| set_chosen.set(o_set.clone())>
                                     {o}
                                 </button>
                             </li>
                         }
                     } />
            </ul>
            <Show when=move || !chosen.get().is_empty()>
                <p class="mt-1 text-slate-900">"Chosen: " {chosen}</p>
            </Show>
        </div>
    }
}
