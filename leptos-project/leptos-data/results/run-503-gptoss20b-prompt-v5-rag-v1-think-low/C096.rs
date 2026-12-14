use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(String::from("all"));
    let next_id = signal(0u32);

    let visible = Memo::new(move |_| {
        let f = filter.get();
        todos.get()
            .iter()
            .filter(|t| match f.as_str() {
                "all" => true,
                "done" => t.done,
                "active" => !t.done,
                _ => true,
            })
            .cloned()
            .collect::<Vec<_>>()
    });

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="New todo"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| {
                            let t = text.get().trim().to_string();
                            if !t.is_empty() {
                                let id = next_id.get();
                                next_id.update(|n| *n += 1);
                                set_todos.update(|v| v.push(Todo { id, text: t, done: false }));
                            }
                            set_text.set(String::new());
                        }>
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {["all", "active", "done"].map(|f| {
                    let f_owned = f.to_string();
                    let f_clone = f_owned.clone();
                    view! {
                        <button key=f_owned
                                class=move || if f_clone == filter.get() {
                                    "font-semibold text-slate-900 underline"
                                } else {
                                    "text-slate-500"
                                }
                                on:click=move |_| set_filter.set(f_clone.clone())>
                            {f_clone}
                        </button>
                    }
                })}
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible.get()
                     key=|t| t.id
                     children=move |t| {
                         let t_clone = t.clone();
                         view! {
                             <li>
                                 <label class="flex items-center gap-2">
                                     <input type="checkbox"
                                            prop:checked=move || t_clone.done
                                            on:change=move |_| {
                                                set_todos.update(|v| {
                                                    for x in v.iter_mut() {
                                                        if x.id == t_clone.id {
                                                            x.done = !x.done;
                                                        }
                                                    }
                                                });
                                            } />
                                     <span class=move || if t_clone.done { "line-through text-slate-400" } else { "text-slate-700" }>
                                         {t_clone.text}
                                     </span>
                                     <button class="ml-2 text-red-600"
                                             on:click=move |_| {
                                                 set_todos.update(|v| v.retain(|x| x.id != t_clone.id));
                                             }>
                                         "x"
                                     </button>
                                 </label>
                             </li>
                         }
                     } />
            </ul>
        </div>
    }
}

#[derive(Clone)]
struct Todo {
    id: u32,
    text: String,
    done: bool,
}