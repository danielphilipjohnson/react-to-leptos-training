use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[derive(Clone, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}

impl Filter {
    fn as_str(&self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Active => "active",
            Filter::Done => "done",
        }
    }
}

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(Filter::All);
    let next_id = std::cell::RefCell::new(0usize);

    let add = move || {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        let id = next_id.borrow_mut();
        set_todos.update(|ts| {
            ts.push(Todo {
                id: *id,
                text: t.clone(),
                done: false,
            });
        });
        *id += 1;
        set_text.set(String::new());
    };

    let visible = Memo::new(move |_| {
        todos.get().iter().cloned().filter(|t| match filter.get() {
            Filter::All => true,
            Filter::Done => t.done,
            Filter::Active => !t.done,
        }).collect::<Vec<_>>()
    });

    let filters = vec![Filter::All, Filter::Active, Filter::Done];

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    value=move || text.get()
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
                <For each=move || filters.clone() key=|f| f.clone() children=move |f| {
                    let is_active = move || filter.get() == f;
                    view! {
                        <button
                            key=f.clone()
                            class=move || if is_active() {
                                "font-semibold text-slate-900 underline"
                            } else {
                                "text-slate-500"
                            }
                            on:click=move |_| set_filter.set(f.clone())
                        >
                            {f.as_str()}
                        </button>
                    }
                } />
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible.get() key=|t| t.id children=move |t| {
                    view! {
                        <li key=t.id>
                            <label class="flex items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked=move || t.done
                                    on:change=move |_| {
                                        set_todos.update(|ts| {
                                            for x in ts.iter_mut() {
                                                if x.id == t.id {
                                                    x.done = !x.done;
                                                    break;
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