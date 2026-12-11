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
                    on:input=move |ev| set_text.set(event_target_value(&ev))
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
                    each=move || vec!["all", "active", "done"]
                    key=|f| f.clone()
                    children=move |f| {
                        let is_active = move || filter.get() == f;
                        view! {
                            <button
                                class={move || if is_active().then_some("font-semibold text-slate-900 underline").or_else(|| Some("text-slate-500"))}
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
                        let filter_val = filter.get();
                        todos.get().into_iter().filter(|t| {
                            if filter_val == "all" { true } else if filter_val == "done" { t.done } else { !t.done }
                        }).collect::<Vec<_>>()
                    }
                    key=|t| t.id.clone()
                    children=move |t| {
                        let id = t.id.clone();
                        let text_val = t.text.clone();
                        let done = t.done.clone();

                        view! {
                            <li>
                                <label class="flex items-center gap-2">
                                    <input
                                        type="checkbox"
                                        prop:checked=move || done.get()
                                        on:change=move |ev| set_todos.update(|ts| {
                                            ts.iter_mut().for_each(|x| {
                                                if x.id == id {
                                                    x.done = !done.get();
                                                }
                                            });
                                        })
                                    />
                                    <span class={move || if done.get() { "line-through text-slate-400" }.else(|| Some("text-slate-700"))}>{text_val}</span>
                                    <button
                                        class="ml-2 text-red-600"
                                        on:click=move |_| set_todos.update(|ts| ts.retain(|x| x.id != id))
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
    let text_val = text.get().trim();
    if !text_val.is_empty() {
        set_todos.update(|ts| {
            *ts = ts.clone().into_iter().chain(vec![Todo {
                id: next_id.get(),
                text: text_val.to_string(),
                done: false,
            }]).collect();
        });
        set_text.set("");
    }
}

#[derive(Clone)]
struct Todo {
    id: u32,
    text: String,
    done: bool,
}