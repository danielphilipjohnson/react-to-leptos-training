```rust
use leptos::prelude::*;
use std::collections::VecDeque;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(VecDeque::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal("all");

    let add = move || {
        let t = text.get().trim().to_string();
        if !t.is_empty() {
            set_todos.update(|ts| {
                ts.push_back(Todo {
                    id: next_id,
                    text: t.clone(),
                    done: false,
                });
            });
            set_text.set(String::new());
            next_id += 1;
        }
    };

    let visible = move || {
        todos.get().iter().filter(|t| match filter.get() {
            "all" => true,
            "done" => t.done,
            _ => !t.done,
        }).cloned().collect::<Vec<_>>()
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    value=text.get()
                    on:input=move |ev| set_text.set(event_target_value(&ev))
                />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white" on:click=add>
                    Add
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                <For each=move || vec!["all", "active", "done"] key=|f| *f children=move |f| {
                    view! {
                        <button
                            class=move || if f == filter.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                            on:click=move |_| set_filter.set(f)
                        >
                            {f}
                        </button>
                    }
                }/>
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible() key=|t| t.id children=move |t| {
                    view! {
                        <li key=t.id>
                            <label class="flex items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked=t.done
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
                                <span class=move || if t.done { "line-through text-slate-400" } else { "text-slate-700" }>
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
                                    x
                                </button>
                            </label>
                        </li>
                    }
                }/>
            </ul>
        </div>
    }
}

struct Todo {
    id: u32,
    text: String,
    done: bool,
}

static mut next_id: u32 = 0;
```