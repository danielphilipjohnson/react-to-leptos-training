use leptos::prelude::*;

#[component]
pub fn DoneList() -> impl IntoView {
    let (tasks, set_tasks) = signal(vec![
        (0u32, "Write React".to_string(), true),
        (1u32, "Learn Leptos".to_string(), false),
    ]);

    view! {
        <ul class="list-none pl-0">
            <For each=move || tasks.get()
                 key=|t| t.0
                 children=move |(id, text, done)| view! {
                     <li>
                         <label class="flex items-center gap-2 text-slate-700">
                             <input type="checkbox"
                                    prop:checked=move || done
                                    on:change=move |_| set_tasks.update(|v| {
                                        for t in v.iter_mut() {
                                            if t.0 == id { t.2 = !t.2; }
                                        }
                                    }) />
                             <span class=move || if done { "line-through text-slate-400" } else { "" }>{text}</span>
                         </label>
                     </li>
                 } />
        </ul>
    }
}
