use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal("all");

    let add = move || {
        let t = text.get().trim();
        if !t.is_empty() {
            set_todos.update(|v| v.push((next_id, t.to_string(), false)));
            set_text.set(String::new());
        }
    };

    let visible = Memo::new(move |_| {
        let filter = filter.get();
        todos.get()
            .into_iter()
            .filter(move |t| match filter.as_str() {
                "all" => true,
                "active" => t.2,
                "done" => !t.2,
                _ => false,
            })
            .collect::<Vec<_>>()
    });

    let next_id = Scope::new_local().render(move || {
        let id = next_id;
        next_id += 1;
        id
    }).read();

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="New todo"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white" on:click=add>
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {For::new(move || vec!["all", "active", "done"])
                    .key(|f| *f)
                    .each(move |_| filter.get())
                    .fallback(|| view! { <span>"Loading..."</span> })
                    .children(move |f| {
                        let f_clone = f.to_string();
                        view! {
                            <button class=move || if f_clone == filter.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                    on:click=move |_| set_filter.set(f_clone.clone())>
                                {f}
                            </button>
                        }
                    })
                }
            </div>
            <ul class="mt-2 list-disc pl-5">
                {For::new(move || visible.get())
                    .key(|t| t.0)
                    .each(move |t| t)
                    .fallback(|| view! { <span>"Loading..."</span> })
                    .children(move |(id, text, done)| {
                        let id_clone = id;
                        let text_clone = text.clone();
                        let done_clone = done;
                        view! {
                            <li>
                                <label class="flex items-center gap-2">
                                    <input type="checkbox"
                                           prop:checked=move || done_clone
                                           on:change=move |ev| set_todos.update(move |v| v.iter_mut().find(|t| t.0 == id_clone).map(|t| t.2 = event_target_checked(&ev))) />
                                    <span class=move || if done_clone { "line-through text-slate-400" } else { "text-slate-700" }>
                                        {text_clone}
                                    </span>
                                    <button class="ml-2 text-red-600"
                                            on:click=move |_| set_todos.update(move |v| v.retain(|t| t.0 != id_clone))>x</button>
                                </label>
                            </li>
                        }
                    })
                }
            </ul>
        </div>
    }
}
