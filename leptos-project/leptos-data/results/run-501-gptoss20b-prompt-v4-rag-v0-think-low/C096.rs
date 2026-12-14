use leptos::prelude::*;

#[derive(Clone)]
struct Todo {
    id: u32,
    text: String,
    done: bool,
}

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(String::from("all"));
    let (next_id, set_next_id) = signal(0u32);

    let visible = Memo::new(move |_| {
        let v = todos.get();
        let f = filter.get();
        v.iter()
            .filter(|t| match f.as_str() {
                "all" => true,
                "done" => t.done,
                _ => !t.done,
            })
            .cloned()
            .collect::<Vec<Todo>>()
    });

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    prop:value=move || text.get()
                    on:input=move |ev| set_text.set(event_target_value(&ev))
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| {
                        let t = text.get().trim().to_string();
                        if t.is_empty() { return; }
                        let id = next_id.get();
                        set_next_id.update(|n| *n += 1);
                        set_todos.update(|v| v.push(Todo { id, text: t, done: false }));
                        set_text.set(String::new());
                    }
                >
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                <For each=move || vec!["all", "active", "done"]
                     key=|f| *f
                     children=move |f| view! {
                         <button
                             class=move || {
                                 if f == filter.get() {
                                     "font-semibold text-slate-900 underline"
                                 } else {
                                     "text-slate-500"
                                 }
                             }
                             on:click=move |_| set_filter.set((*f).to_string())
                         >
                             {f}
                         </button>
                     } />
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible.get()
                     key=|t| t.id
                     children=move |t| view! {
                         <li>
                             <label class="flex items-center gap-2">
                                 <input
                                     type="checkbox"
                                     prop:checked=move || t.done
                                     on:change=move |_| {
                                         set_todos.update(|v| {
                                             for todo in v.iter_mut() {
                                                 if todo.id == t.id {
                                                     todo.done = !todo.done;
                                                 }
                                             }
                                         });
                                     }
                                 />
                                 <span class=move || if t.done { "line-through text-slate-400" } else { "text-slate-700" }>
                                     {t.text}
                                 </span>
                                 <button
                                     class="ml-2 text-red-600"
                                     on:click=move |_| {
                                         set_todos.update(|v| {
                                             v.retain(|x| x.id != t.id);
                                         });
                                     }
                                 >
                                     "x"
                                 </button>
                             </label>
                         </li>
                     } />
            </ul>
        </div>
    }
}