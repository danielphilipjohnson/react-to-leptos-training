use leptos::prelude::*;

#[component]
pub fn TodoStats() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String, bool)>::new());
    let (text, set_text) = signal(String::new());
    let (next_id, set_next_id) = signal(0u32);
    let stats = Memo::new(move |_| {
        let v = todos.get();
        (v.len(), v.iter().filter(|t| t.2).count())
    });

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="Todo"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| {
                            let t = text.get().trim().to_string();
                            if !t.is_empty() {
                                let id = next_id.get();
                                set_next_id.update(|n| *n += 1);
                                set_todos.update(|v| v.push((id, t, false)));
                            }
                            set_text.set(String::new());
                        }>
                    "Add"
                </button>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || { let (n, d) = stats.get(); format!("{n} total, {d} done") }}
            </p>
            <ul class="mt-1 list-disc pl-5">
                <For each=move || todos.get()
                     key=|t| t.0
                     children=move |(id, text, done)| view! {
                         <li>
                             <label class="flex items-center gap-2 text-slate-700">
                                 <input type="checkbox"
                                        prop:checked=move || done
                                        on:change=move |_| set_todos.update(|v| {
                                            for t in v.iter_mut() {
                                                if t.0 == id { t.2 = !t.2; }
                                            }
                                        }) />
                                 {text}
                             </label>
                         </li>
                     } />
            </ul>
        </div>
    }
}
