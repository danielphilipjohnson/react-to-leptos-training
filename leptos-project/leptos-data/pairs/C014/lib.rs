use leptos::prelude::*;

#[component]
pub fn RemoveTodo() -> impl IntoView {
    let (todos, set_todos) = signal(vec![
        (0u32, "Write React".to_string()),
        (1u32, "Learn Leptos".to_string()),
    ]);

    view! {
        <ul class="list-disc pl-5">
            <For each=move || todos.get()
                 key=|todo| todo.0
                 children=move |(id, text)| view! {
                     <li>
                         {text}
                         <button class="ml-2 text-red-600"
                                 on:click=move |_| set_todos.update(|v| v.retain(|t| t.0 != id))>
                             "Remove"
                         </button>
                     </li>
                 } />
        </ul>
    }
}
