use leptos::prelude::*;

#[derive(Clone)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(String::from("all"));
    let (next_id, set_next_id) = signal(0usize);

    let add = move || {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        let id = next_id.get();
        set_next_id.update(|n| *n += 1);
        set_todos.update(|ts| {
            let mut new = ts.clone();
            new.push(Todo { id, text: t, done: false });
            new
        });
        set_text.set(String::new());
    };

    let visible = Memo::new(move |_| {
        let f = filter.get();
        todos
            .get()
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
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    prop:value=move || text.get()
                    on:input=move |ev| set_text.set(event_target_value(&ev))
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| add()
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
                        view! {
                            <button
                                class=move || {
                                    if f_str == filter.get() {
                                        "font-semibold text-slate-900 underline"
                                    } else {
                                        "text-slate-500"
                                    }
                                }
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
                    each=move || visible.get()
                    key=|t| t.id
                    children=move |t| {
                        let id = t.id;
                        view! {
                            <li>
                                <label class="flex items-center gap-2">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || t.done
                                        on:change=move |_| {
                                            set_todos.update(|ts| {
                                                ts.iter()
                                                    .map(|x| {
                                                        if x.id == id {
                                                            let mut y = x.clone();
                                                            y.done = !y.done;
                                                            y
                                                        } else {
                                                            x.clone()
                                                        }
                                                    })
                                                    .collect::<Vec<_>>()
                                            })
                                        }
                                    />
                                    <span class=move || {
                                        if t.done {
                                            "line-through text-slate-400"
                                        } else {
                                            "text-slate-700"
                                        }
                                    }>
                                        {t.text}
                                    </span>
                                    <button
                                        class="ml-2 text-red-600"
                                        on:click=move |_| {
                                            set_todos.update(|ts| {
                                                ts.iter()
                                                    .filter(|x| x.id != id)
                                                    .cloned()
                                                    .collect::<Vec<_>>()
                                            })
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