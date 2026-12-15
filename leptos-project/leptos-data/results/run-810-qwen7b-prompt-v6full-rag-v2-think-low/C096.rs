```rust
use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal("all".to_string());

    let add = move || {
        let t = text.get().trim().to_string();
        if !t.is_empty() {
            let next_id = todos.get().len() as u32;
            set_todos.update(|v| v.push((next_id, t.clone(), false)));
            set_text.set(String::new());
        }
    };

    let visible = move || {
        let f = filter.get();
        todos.get().iter().filter(|t| {
            f == "all" || (f == "done" && t.2) || (f == "active" && !t.2)
        }).cloned().collect::<Vec<_>>()
    };

    view! {
        <div>
            <div class="flex gap-2">
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="New todo"
                    prop:value=move || text.get()
                    on:input=move |ev| set_text.set(event_target_value(&ev))
                />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white" on:click=move |_| add()>
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                <For each=move || vec!["all".to_string(), "active".to_string(), "done".to_string()]
                     key=|f| f.clone()
                     children=move |f| {
                         let f_clone = f.clone();
                         view! {
                             <button
                                 class=move || if f_clone == filter.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                 on:click=move |_| set_filter.set(f_clone.clone())
                             >
                                 {f_clone}
                             </button>
                         }
                     } />
            </div>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || visible()
                     key=|t| t.0
                     children=move |(id, text, done)| view! {
                         <li key={id}>
                             <label class="flex items-center gap-2">
                                 <input
                                     type="checkbox"
                                     prop:checked=move || done
                                     on:change=move |_| set_todos.update(|v| {
                                         for t in v.iter_mut() {
                                             if t.0 == id { t.2 = !t.2; }
                                         }
                                     })
                                 />
                                 <span class=move || if done { "line-through text-slate-400" } else { "text-slate-700" }>{text}</span>
                                 <button
                                     class="ml-2 text-red-600"
                                     on:click=move |_| set_todos.update(|v| v.retain(|x| x.0 != id))
                                 >
                                     "x"
                                 </button>
                             </label>
                         </li>
                     } />
            </ul>
        </div>
    }
}
```