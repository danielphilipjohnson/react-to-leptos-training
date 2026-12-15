use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal("all");

    let add = move || {
        let t = text.get().trim().to_string();
        if !t.is_empty() {
            set_todos.update(|v| v.push((next_id.get(), t.clone(), false)));
            set_text.set(String::new());
        }
    };

    let visible = Memo::new(move |_| {
        let f = filter.get();
        todos.get().into_iter().filter(move |(_, _, done)| match f.as_str() {
            "all" => true,
            "done" => *done,
            _ => !*done,
        }).collect::<Vec<_>>()
    });

    let next_id = Scope::new_unique();

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="New todo"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| add()>
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                <For each=move || vec!["all", "active", "done"]
                     key=|f| *f
                     children=move |f| {
                         let f_clone = f.to_string();
                         view! {
                             <button class=move || if filter.get() == f_clone { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                     on:click=move |_| set_filter.set(f_clone.clone())>
                                 {f_clone}
                             </button>
                         }
                     } />
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible.get()
                     key=|&(id, _, _)| id
                     children=move |(id, t, done)| {
                         let id_clone = id;
                         let t_clone = t.clone();
                         let done_clone = done;
                         view! {
                             <li>
                                 <label class="flex items-center gap-2">
                                     <input type="checkbox"
                                            prop:checked=move || done_clone
                                            on:change=move |_| set_todos.update(move |v| {
                                                for t in v.iter_mut() {
                                                    if t.0 == id_clone {
                                                        t.2 = !t.2;
                                                    }
                                                }
                                            }) />
                                     <span class=move || if done_clone { "line-through text-slate-400" } else { "text-slate-700" }>
                                         {t_clone}
                                     </span>
                                     <button class="ml-2 text-red-600"
                                             on:click=move |_| set_todos.update(move |v| v.retain(move |t| t.0 != id_clone))>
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
