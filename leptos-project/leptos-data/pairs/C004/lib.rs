use leptos::prelude::*;

#[component]
pub fn AddTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<(u32, String)>::new());
    let (text, set_text) = signal(String::new());
    let (next_id, set_next_id) = signal(0u32);

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="New todo"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| {
                        let trimmed = text.get().trim().to_string();
                        if trimmed.is_empty() { return; }
                        let id = next_id.get();
                        set_next_id.update(|n| *n += 1);
                        set_todos.update(|v| v.push((id, trimmed)));
                        set_text.set(String::new());
                    }>
                "Add"
            </button>
            <ul class="mt-2 list-disc pl-5">
                <For each=move || todos.get()
                     key=|todo| todo.0
                     children=move |todo| view! { <li>{todo.1}</li> } />
            </ul>
        </div>
    }
}
