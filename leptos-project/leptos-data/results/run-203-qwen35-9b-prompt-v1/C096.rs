use:leptos::*;
use:leptos::html::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = create_signal(Vec::<Todo>::new());
    let (text, set_text) = create_signal(String::new());
    let (filter, set_filter) = create_signal(Filter::All);
    let next_id = RwSignal::new(0);

    let add = move |_| {
        let t = text.read().trim();
        if !t.is_empty() {
            let id = next_id.write();
            let new_todo = Todo {
                id: *id,
                text: t.to_string(),
                done: false,
            };
            set_todos.update(|ts| ts.push(new_todo));
            set_text.set(String::new());
        }
    };

    let visible = move || {
        todos.read()
            .iter()
            .filter(|t| match filter.read() {
                Filter::All => true,
                Filter::Done => t.done,
                Filter::Active => !t.done,
            })
            .cloned()
            .collect::<Vec<_>>()
    };

    view! {
        div class="flex gap-2" {
            input {
                class: "rounded border border-slate-300 px-3 py-1.5",
                placeholder: "New todo",
                value: text,
                oninput: move |e| set_text.set(e.value()),
                onkeydown: move |e| {
                    if e.key() == "Enter" {
                        add();
                    }
                },
            }
            button {
                class: "rounded bg-slate-900 px-3 py-1.5 text-white",
                onclick: move |_| add(),
                "Add"
            }
        }
        div class="mt-2 flex gap-2" {
            for Filter::All..=Filter::Done {
                let f = *it;
                button {
                    key: f,
                    class: match &f {
                        Filter::All => if filter.read() == &Filter::All { "font-semibold text-slate-900 underline" } else { "text-slate-500" },
                        Filter::Active => if filter.read() == &Filter::Active { "font-semibold text-slate-900 underline" } else { "text-slate-500" },
                        Filter::Done => if filter.read() == &Filter::Done { "font-semibold text-slate-900 underline" } else { "text-slate-500" },
                    },
                    onclick: move |_| set_filter.set(f),
                    match f {
                        Filter::All => "all",
                        Filter::Active => "active",
                        Filter::Done => "done",
                    }
                }
            }
        }
        ul class="mt-2 list-disc pl-5" {
            for t in visible() {
                li key: t.id {
                    label class:"flex items-center gap-2" {
                        input {
                            type: "checkbox",
                            checked: t.done,
                            onchange: move |_| {
                                let mut new_todos = todos.read().clone();
                                let idx = new_todos.iter().position(|x| x.id == t.id).unwrap();
                                new_todos[idx].done = !new_todos[idx].done;
                                set_todos.set(new_todos);
                            },
                        }
                        span {
                            class: if t.done { "line-through text-slate-400" } else { "text-slate-700" },
                            t.text
                        }
                        button {
                            class: "ml-2 text-red-600",
                            onclick: move |_| {
                                let mut new_todos = todos.read().clone();
                                new_todos.retain(|x| x.id != t.id);
                                set_todos.set(new_todos);
                            },
                            "x"
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
struct Todo {
    id: u32,
    text: String,
    done: bool,
}