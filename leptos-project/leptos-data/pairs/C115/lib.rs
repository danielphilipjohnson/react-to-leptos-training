use leptos::prelude::*;

#[component]
pub fn ReorderList() -> impl IntoView {
    let (items, set_items) = signal(vec![
        (0u32, "Fix login bug".to_string()),
        (1u32, "Write docs".to_string()),
        (2u32, "Review PRs".to_string()),
        (3u32, "Deploy staging".to_string()),
    ]);

    let move_item = move |index: usize, dir: i32| {
        set_items.update(|list| {
            let target = index as i32 + dir;
            if target < 0 || target >= list.len() as i32 {
                return;
            }
            list.swap(index, target as usize);
        });
    };

    view! {
        <ul class="list-none pl-0">
            <For each=move || items.get()
                 key=|item| item.0
                 children=move |(id, text)| {
                     let index = Memo::new(move |_| {
                         items.get().iter().position(|i| i.0 == id).unwrap_or(0)
                     });
                     let is_first = Memo::new(move |_| index.get() == 0);
                     let is_last = Memo::new(move |_| index.get() == items.get().len() - 1);
                     view! {
                         <li class="flex items-center gap-2 py-1">
                             <span class="text-slate-700">{text}</span>
                             <button class="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
                                     disabled=move || is_first.get()
                                     on:click=move |_| move_item(index.get(), -1)>
                                 "↑"
                             </button>
                             <button class="rounded bg-slate-200 px-2 py-0.5 text-sm"
                                     disabled=move || is_last.get()
                                     on:click=move |_| move_item(index.get(), 1)>
                                 "↓"
                             </button>
                         </li>
                     }
                 } />
        </ul>
    }
}
