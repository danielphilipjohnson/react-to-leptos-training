use leptos::prelude::*;

#[component]
pub fn Accordion() -> impl IntoView {
    let (open, set_open) = signal(Some(0usize));
    let items = vec![
        (0usize, "What is Leptos?", "A fine-grained reactive Rust web framework."),
        (1usize, "Why signals?", "State updates propagate without re-rendering the tree."),
    ];

    view! {
        <div class="divide-y divide-slate-200 rounded border border-slate-200">
            <For each=move || items.clone()
                 key=|item| item.0
                 children=move |(idx, title, body)| view! {
                     <div>
                         <button class="w-full px-4 py-2 text-left font-medium text-slate-900"
                                 on:click=move |_| set_open.update(|o| *o = if *o == Some(idx) { None } else { Some(idx) })>
                             {title}
                         </button>
                         <Show when=move || open.get() == Some(idx)>
                             <p class="px-4 pb-3 text-slate-600">{body}</p>
                         </Show>
                     </div>
                 } />
        </div>
    }
}
