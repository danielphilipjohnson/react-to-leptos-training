use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal("all");

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="New todo"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| {
                            let t = text.get().trim();
                            if !t.is_empty() {
                                let id = todos.get().len() as u32;
                                set_todos.update(|v| v.push((id, t.to_string(), false)));
                            }
                            set_text.set(String::new());
                        }>
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {For::new(move || vec!["all", "active", "done"])
                 .key(|f| *f)
                 .children(move |f| {
                     let f_clone = f.to_string();
                     view! {
                         <button class=move || if f_clone == filter.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                 on:click=move |_| set_filter.set(f_clone.clone())>
                             {f}
                         </button>
                     }
                 })
                 .fallback(move || view! {})}
            </div>
            <ul class="mt-2 list-disc pl-5">
                {For::new(move || {
                    let v = todos.get();
                    match filter.get().as_str() {
                        "all" => Some(v.iter().cloned()),
                        "active" => Some(v.iter().filter(|t| !t.2).cloned()),
                        "done" => Some(v.iter().filter(|t| t.2).cloned()),
                        _ => None,
                    }
                })
                 .key(|(id, _, _)| *id)
                 .children(move |(id, text, done)| {
                     let id_clone = id;
                     let text_clone = text.clone();
                     let done_clone = done;
                     view! {
                         <li>
                             <label class="flex items-center gap-2">
                                 <input type="checkbox"
                                        prop:checked=move || done_clone
                                        on:change=move |_| set_todos.update(|v| {
                                            for t in v.iter_mut() {
                                                if t.0 == id_clone { t.2 = !t.2; }
                                            }
                                        }) />
                                 <span class=move || if done_clone { "line-through text-slate-400" } else { "text-slate-700" }>{text_clone}</span>
                                 <button class="ml-2 text-red-600"
                                         on:click=move |_| set_todos.update(|v| v.retain(|t| t.0 != id_clone))>x</button>
                             </label>
                         </li>
                     }
                 })
                 .fallback(move || view! {})}
            </ul>
        </div>
    }
}
