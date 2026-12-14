```rust
use leptos::*;

#[derive(Clone, Debug, PartialEq)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = create_signal(Vec::<Todo>::new());
    let (text, set_text) = create_signal(String::new());
    let (filter, set_filter) = create_signal("all".to_string());
    let next_id = create_rw_signal(0usize);

    let add = move |_| {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        set_todos.update(|ts| {
            ts.push(Todo {
                id: next_id.get(),
                text: t,
                done: false,
            });
        });
        next_id.update(|id| *id += 1);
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
        }).collect::<Vec<_>>()
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    r#type="text"
                    prop:value=text
                    on:input=move |ev| {
                        set_text.set(event_target_value(&ev));
                    }
                />
                <button
                    class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=add
                >
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {move || ["all", "active", "done"].iter().map(|&f| {
                    let f_str = f.to_string();
                    let is_active = f_str == filter.get();
                    view! {
                        <button
                            class=move || if is_active { "font-semibold text-slate-900 underline" } else { "text-slate-500" }.to_string()
                            on:click=move |_| set_filter.set(f_str.clone())
                        >
                            {f_str}
                        </button>
                    }
                }).collect_view()}
            </div>
            <ul class="mt-2 list-disc pl-5">
                {move || visible().into_iter().map(|t| {
                    let t = t.clone();
                    view! {
                        <li key=t.id.to_string()>
                            <label class="flex items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked=move || t.done
                                    on:change=move |_| {
                                        set_todos.update(|ts| {
                                            for item in ts.iter_mut() {
                                                if item.id == t.id {
                                                    item.done = !item.done;
                                                }
                                            }
                                        });
                                    }
                                />
                                <span class=move || if t.done { "line-through text-slate-400" } else { "text-slate-700" }.to_string()>
                                    {t.text}
                                </span>
                                <button
                                    class="ml-2 text-red-600"
                                    on:click=move |_| {
                                        set_todos.update(|ts| {
                                            ts.retain(|x| x.id != t.id);
                                        });
                                    }
                                >
                                    "x"
                                </button>
                            </label>
                        </li>
                    }
                }).collect_view()}
            </ul>
        </div>
    }
}
```