use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal("all");

    let add = move || {
        let t = text.get().trim().to_string();
        if !t.is_empty() {
            set_todos.update(|ts| {
                ts.push(Todo {
                    id: nextId,
                    text: t.clone(),
                    done: false,
                });
                nextId += 1;
            });
            set_text.set(String::new());
        }
    };

    let visible = move || {
        todos.get().iter().filter(|t| {
            match filter.get().as_str() {
                "all" => true,
                "done" => t.done,
                "active" => !t.done,
                _ => unreachable!(),
            }
        }).cloned().collect::<Vec<_>>()
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    value=move || text.get()
                    on:input=move |ev| set_text.set(event_target_value(&ev))
                />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white" on:click=move |_| add()>
                    Add
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {(["all", "active", "done"] as Vec<&str>).iter().map(|f| {
                    view! {
                        <button
                            key=f
                            class=move || if f == filter.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                            on:click=move |_| set_filter.set(f.to_string())
                        >
                            {f}
                        </button>
                    }
                }).collect::<Vec<_>>()}
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible() key=|t| t.id children=move |t| view! {
                    <li key=t.id>
                        <label class="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked=move || t.done
                                on:change=move |_| {
                                    set_todos.update(|ts| {
                                        let index = ts.iter().position(|x| x.id == t.id).unwrap();
                                        ts[index].done = !ts[index].done;
                                    });
                                }
                            />
                            <span class=move || if t.done { "line-through text-slate-400" } else { "text-slate-700" }>{t.text}</span>
                            <button
                                class="ml-2 text-red-600"
                                on:click=move |_| {
                                    set_todos.update(|ts| {
                                        let index = ts.iter().position(|x| x.id == t.id).unwrap();
                                        ts.remove(index);
                                    });
                                }
                            >
                                x
                            </button>
                        </label>
                    </li>
                }/>
            </ul>
        </div>
    }
}

#[derive(Clone)]
struct Todo {
    id: u32,
    text: String,
    done: bool,
}

static mut nextId: u32 = 0;