use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct Todo {
    id: i32,
    text: String,
    done: bool,
}

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(String::from("all"));
    
    let mut next_id = 0;

    let add = move |_| {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        set_todos.update(|ts| {
            ts.push(Todo {
                id: next_id,
                text: t.clone(),
                done: false,
            });
            next_id += 1;
        });
        set_text.set(String::new());
    };

    let visible = move || {
        let current_filter = filter.get();
        todos.get().into_iter().filter(|t| {
            match current_filter.as_str() {
                "all" => true,
                "done" => t.done,
                "active" => !t.done,
                _ => true,
            }
        }).collect::<Vec<Todo>>()
    };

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
                    on:click=add
                >
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                <For
                    each=move || vec!["all", "active", "done"]
                    key=|f| f.to_string()
                    children=move |f| {
                        let f_str = f.to_string();
                        let is_active = move || f_str == filter.get();
                        view! {
                            <button
                                class=move || if is_active() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                on:click=move |_| set_filter.set(f_str.clone())
                            >
                                {f_str}
                            </button>
                        }
                    }
                />
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For
                    each=move || visible()
                    key=|t| t.id
                    children=move |t| {
                        let id = t.id;
                        let text = t.text.clone();
                        let is_done = t.done;
                        
                        view! {
                            <li>
                                <label class="flex items-center gap-2">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || is_done
                                        on:change=move |_| {
                                            set_todos.update(|ts| {
                                                for item in ts.iter_mut() {
                                                    if item.id == id {
                                                        item.done = !item.done;
                                                    }
                                                }
                                            });
                                        }
                                    />
                                    <span class=move || if is_done { "line-through text-slate-400" } else { "text-slate-700" }>
                                        {text}
                                    </span>
                                    <button
                                        class="ml-2 text-red-600"
                                        on:click=move |_| {
                                            set_todos.update(|ts| {
                                                ts.retain(|x| x.id != id);
                                            });
                                        }
                                    >
                                        "x"
                                    </button>
                                </label>
                            </li>
                        }
                    }
                />
            </ul>
        </div>
    }
}