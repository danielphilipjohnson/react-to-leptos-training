use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(String::from("all"));
    let (next_id, set_next_id) = signal(0u32);

    let visible = Memo::new(move |_| {
        let f = filter.get();
        todos.get()
            .iter()
            .filter(|(_, _, done)| {
                if f == "all" {
                    true
                } else if f == "done" {
                    *done
                } else {
                    !*done
                }
            })
            .cloned()
            .collect::<Vec<_>>()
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
                        if !t.is_empty() {
                            let id = next_id.get();
                            set_next_id.update(|n| *n += 1);
                            set_todos.update(|v| v.push((id, t, false)));
                        }
                        set_text.set(String::new());
                    }
                >
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {["all", "active", "done"].map(|f| {
                    let f_owned = f.to_string();
                    let f_clone = f_owned.clone();
                    view! {
                        <button
                            key=f_owned
                            class=move || if f_clone == filter.get() {
                                "font-semibold text-slate-900 underline"
                            } else {
                                "text-slate-500"
                            }
                            on:click=move |_| set_filter.set(f_clone.clone())
                        >
                            {f_clone}
                        </button>
                    }
                })}
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible.get()
                     key=|t| t.0
                     children=move |(id, text, done)| view! {
                         <li>
                             <label class="flex items-center gap-2">
                                 <input
                                     type="checkbox"
                                     prop:checked=move || done
                                     on:change=move |_| {
                                         set_todos.update(|v| {
                                             for t in v.iter_mut() {
                                                 if t.0 == id {
                                                     t.2 = !t.2;
                                                 }
                                             }
                                         })
                                     }
                                 />
                                 <span class=move || if done { "line-through text-slate-400" } else { "text-slate-700" }>
                                     {text}
                                 </span>
                                 <button
                                     class="ml-2 text-red-600"
                                     on:click=move |_| {
                                         set_todos.update(|v| v.retain(|t| t.0 != id));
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