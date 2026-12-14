use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct Todo {
    id: i32,
    text: String,
    done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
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

static mut NEXT_ID: i32 = 0;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(Filter::All);

    let add = move |_| {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        
        let id = unsafe {
            NEXT_ID += 1;
            NEXT_ID
        };

        set_todos.update(|ts| {
            ts.push(Todo {
                id,
                text: t,
                done: false,
            });
        });
        set_text.set(String::new());
    };

    let visible = move || {
        let current_filter = filter.get();
        todos.get().into_iter().filter(|t| {
            match current_filter {
                Filter::All => true,
                Filter::Done => t.done,
                Filter::Active => !t.done,
            }
        }).collect::<Vec<Todo>>()
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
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
                {move || [Filter::All, Filter::Active, Filter::Done].into_iter().map(|f| {
                    let f_clone = f;
                    view! {
                        <button
                            class=move || if f_clone == filter.get() {
                                "font-semibold text-slate-900 underline".to_string()
                            } else {
                                "text-slate-500".to_string()
                            }
                            on:click=move |_| set_filter.set(f_clone)
                        >
                            {f_clone.as_str()}
                        </button>
                    }
                }).collect_view()}
            </div>
            <ul class="mt-2 list-disc pl-5">
                {move || visible().into_iter().map(|t| {
                    let t_clone = t.clone();
                    let todos_clone = todos.clone();
                    let set_todos_clone = set_todos.clone();
                    
                    view! {
                        <li key=t_clone.id>
                            <label class="flex items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked=move || t_clone.done
                                    on:change=move |_| {
                                        set_todos_clone.update(|ts| {
                                            for x in ts.iter_mut() {
                                                if x.id == t_clone.id {
                                                    x.done = !x.done;
                                                }
                                            }
                                        });
                                    }
                                />
                                <span class=move || if t_clone.done {
                                    "line-through text-slate-400".to_string()
                                } else {
                                    "text-slate-700".to_string()
                                }>
                                    {t_clone.text}
                                </span>
                                <button
                                    class="ml-2 text-red-600"
                                    on:click=move |_| {
                                        set_todos_clone.update(|ts| {
                                            ts.retain(|x| x.id != t_clone.id);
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