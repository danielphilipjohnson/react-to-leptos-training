use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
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
        let todos_list = todos.get();
        let current_filter = filter.get();
        todos_list
            .iter()
            .filter(|t| {
                match current_filter.as_str() {
                    "all" => true,
                    "done" => t.done,
                    "active" => !t.done,
                    _ => true,
                }
            })
            .copied()
            .collect::<Vec<Todo>>()
    });

    let add = move |_| {
        let trimmed = text.get().trim().to_string();
        if !trimmed.is_empty() {
            let id = next_id.get();
            set_next_id.update(|n| *n += 1);
            set_todos.update(|v| v.push(Todo {
                id,
                text: trimmed,
                done: false,
            }));
            set_text.set(String::new());
        }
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
                {move || {
                    let filters = vec!["all", "active", "done"];
                    let current = filter.get();
                    let mut view = Vec::new();
                    for f in filters {
                        let is_active = f == current;
                        view.push(view! {
                            <button
                                class=move || if is_active { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                on:click=move |_| set_filter.set(f.to_string())
                            >
                                {f}
                            </button>
                        });
                    }
                    view
                }.into_iter().collect::<Vec<_>>()}
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For
                    each=move || visible.get()
                    key=|t| t.id
                    children=move |t| {
                        let id = t.id;
                        let text_val = t.text.clone();
                        let done_val = t.done;
                        view! {
                            <li>
                                <label class="flex items-center gap-2">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || done_val
                                        on:change=move |_| {
                                            set_todos.update(|v| {
                                                for item in v.iter_mut() {
                                                    if item.id == id {
                                                        item.done = !item.done;
                                                    }
                                                }
                                            });
                                        }
                                    />
                                    <span class=move || if done_val { "line-through text-slate-400" } else { "text-slate-700" }>
                                        {text_val}
                                    </span>
                                    <button
                                        class="ml-2 text-red-600"
                                        on:click=move |_| {
                                            set_todos.update(|v| v.retain(|x| x.id != id));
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