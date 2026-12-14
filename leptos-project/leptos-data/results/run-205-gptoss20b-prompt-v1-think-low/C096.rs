```rust
use leptos::*;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Clone)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[component]
pub fn MiniTodo(cx: Scope) -> impl IntoView {
    let todos = use_state(cx, || Vec::<Todo>::new());
    let text = use_state(cx, || String::new());
    let filter = use_state(cx, || Filter::All);
    let next_id = use_state(cx, || 0usize);

    let add = move |_| {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        let id = *next_id.get();
        next_id.set(id + 1);
        todos.update(|ts| ts.push(Todo { id, text: t, done: false }));
        text.set(String::new());
    };

    let visible = todos
        .get()
        .iter()
        .filter(|t| match *filter.get() {
            Filter::All => true,
            Filter::Done => t.done,
            Filter::Active => !t.done,
        })
        .cloned()
        .collect::<Vec<_>>();

    view! { cx,
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    prop:value=text
                    on:input=move |ev| {
                        let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                        text.set(input.value());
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
                {vec![Filter::All, Filter::Active, Filter::Done].into_iter().map(move |f| {
                    let f_clone = f.clone();
                    let filter_clone = filter.clone();
                    view! { cx,
                        <button
                            key=f_clone.as_str()
                            class=move || {
                                if *filter_clone.get() == f_clone {
                                    "font-semibold text-slate-900 underline"
                                } else {
                                    "text-slate-500"
                                }
                            }
                            on:click=move |_| filter_clone.set(f_clone)
                        >
                            {f_clone.as_str()}
                        </button>
                    }
                }).collect::<Vec<_>>()}
            </div>

            <ul class="mt-2 list-disc pl-5">
                {visible.into_iter().map(move |t| {
                    let todos_clone = todos.clone();
                    view! { cx,
                        <li key=t.id>
                            <label class="flex items-center gap-2">
                                <input
                                    type="checkbox"
                                    prop:checked=t.done
                                    on:change=move |_| {
                                        todos_clone.update(|ts| {
                                            for x in ts.iter_mut() {
                                                if x.id == t.id {
                                                    x.done = !x.done;
                                                    break;
                                                }
                                            }
                                        });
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
                                        todos_clone.update(|ts| {
                                            ts.retain(|x| x.id != t.id);
                                        });
                                    }
                                >
                                    "x"
                                </button>
                            </label>
                        </li>
                    }
                }).collect::<Vec<_>>()}
            </ul>
        </div>
    }
}
```