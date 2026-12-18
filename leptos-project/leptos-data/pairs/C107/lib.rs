use leptos::prelude::*;

#[component]
pub fn TodoCheckboxList() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (next_id, set_next_id) = signal(0u32);

    let remaining = Memo::new(move |_| {
        todos.get().iter().filter(|t| !t.2).count()
    });

    let add = move || {
        let trimmed = text.get().trim().to_string();
        if trimmed.is_empty() { return; }
        let id = next_id.get();
        set_next_id.update(|n| *n += 1);
        set_todos.update(|v| v.push((id, trimmed, false)));
        set_text.set(String::new());
    };

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="New todo"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev))
                   on:keydown=move |ev| {
                       if ev.key() == "Enter" { add(); }
                   } />
            <ul class="mt-2 list-none pl-0">
                <For each=move || todos.get()
                     key=|t| t.0
                     children=move |(id, text, done)| view! {
                         <li class="flex items-center gap-2">
                             <input type="checkbox"
                                    prop:checked=move || done
                                    on:change=move |_| set_todos.update(|v| {
                                        for t in v.iter_mut() {
                                            if t.0 == id { t.2 = !t.2; }
                                        }
                                    }) />
                             <span class=move || if done { "line-through text-slate-400" } else { "text-slate-700" }>
                                 {text}
                             </span>
                             <button class="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
                                     on:click=move |_| set_todos.update(|v| v.retain(|t| t.0 != id))>
                                 "×"
                             </button>
                         </li>
                     } />
            </ul>
            <p class="mt-2 text-slate-500">{remaining} " items left"</p>
        </div>
    }
}
