use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(vec![]);
    let (text, set_text) = signal("");
    let (filter, set_filter) = signal("all");
    let next_id = readable_signal(0);

    add();

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    prop:value=move || text.get()
                    on:input=move |ev| set_text.set(target_value(&ev))
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| add()
                >
                    Add
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                <For
                    each=move || {
                        let filters = vec!["all", "active", "done"];
                        filters.iter().map(|f| f.clone()).collect::<Vec<_>>()
                    }
                    key=|f| *f
                    children=move |f| {
                        view! {
                            <button
                                class={move || if f == filter.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }}
                                on:click=move |_| set_filter.set(f.clone())
                            >
                                {f}
                            </button>
                        }
                    }
                />
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For
                    each=move || {
                        let todos = todos.get();
                        let filter = filter.get();
                        let visible: Vec<Todo> = if filter == "all" {
                            todos.clone()
                        } else if filter == "done" {
                            todos.iter().filter(|t| t.done).cloned().collect()
                        } else {
                            todos.iter().filter(|t| !t.done).cloned().collect()
                        };
                        visible
                    }
                    key=|t| t.id
                    children=move |t| {
                        view! {
                            <li>
                                <label class="flex items-center gap-2">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || t.done.get()
                                        on:change=move |ev| set_todos.update(|ts| {
                                            let mut new_ts = ts.clone();
                                            let idx = new_ts.iter().position(|x| x.id == t.id.get()).unwrap();
                                            new_ts[idx].done = !new_ts[idx].done;
                                            new_ts
                                        })
                                    />
                                    <span class={move || if t.done.get() { "line-through text-slate-400" } else { "text-slate-700" }}>{t.text}</span>
                                    <button
                                        class="ml-2 text-red-600"
                                        on:click=move |_| set_todos.update(|ts| {
                                            let new_ts = ts.iter().filter(|x| x.id != t.id.get()).cloned().collect();
                                            new_ts
                                        })
                                    >
                                        x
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

fn add() {
    let text = text.get();
    let t = text.trim();
    if !t.is_empty() {
        set_todos.update(|ts| {
            let mut new_ts = ts.clone();
            new_ts.push(Todo { id: next_id.get(), text: t.to_string(), done: false });
            next_id.update(|n| *n += 1);
            new_ts
        });
        set_text.set("".to_string());
    }
}