use leptos::prelude::*;

#[component]
pub fn ShoppingList() -> impl IntoView {
    let (items, set_items) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (next_id, set_next_id) = signal(0u32);

    let total = Memo::new(move |_| items.get().len());
    let bought = Memo::new(move |_| items.get().iter().filter(|i| i.2).count());

    let add = move || {
        let trimmed = text.get().trim().to_string();
        if trimmed.is_empty() { return; }
        let id = next_id.get();
        set_next_id.update(|n| *n += 1);
        set_items.update(|v| v.push((id, trimmed, false)));
        set_text.set(String::new());
    };

    view! {
        <div>
            <h2 class="text-lg font-semibold text-slate-700">
                "Shopping List — " {bought} "/" {total} " bought"
            </h2>
            <div class="mt-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="Add item"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev))
                       on:keydown=move |ev| {
                           if ev.key() == "Enter" { add(); }
                       } />
                <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| add()>
                    "Add"
                </button>
            </div>
            <ul class="mt-2 list-none pl-0">
                <For each=move || items.get()
                     key=|i| i.0
                     children=move |(id, text, bought)| view! {
                         <li class="flex items-center gap-2">
                             <input type="checkbox"
                                    prop:checked=move || bought
                                    on:change=move |_| set_items.update(|v| {
                                        for item in v.iter_mut() {
                                            if item.0 == id { item.2 = !item.2; }
                                        }
                                    }) />
                             <span class=move || if bought { "line-through text-slate-400" } else { "text-slate-700" }>
                                 {text}
                             </span>
                             <button class="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
                                     on:click=move |_| set_items.update(|v| v.retain(|i| i.0 != id))>
                                 "×"
                             </button>
                         </li>
                     } />
            </ul>
        </div>
    }
}
