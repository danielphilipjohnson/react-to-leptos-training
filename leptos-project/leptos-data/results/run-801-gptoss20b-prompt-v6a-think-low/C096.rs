use leptos::prelude::*;

#[derive(Clone)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal("all".to_string());
    let (next_id, set_next_id) = signal(0usize);

    let add = move || {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        let id = next_id.get();
        set_next_id.update(|n| *n += 1);
        set_todos.update(|ts| {
            ts.push(Todo {
                id,
                text: t.clone(),
                done: false,
            });
        });
        set_text.set(String::new());
    };

    let visible = Memo::new(move |_| {
        let f = filter.get();
        todos
            .get()
            .iter()
            .filter(|t| match f.as_str() {
                "all" => true,
                "done" => t.done,
                _ => !t.done,
            })
            .cloned()
            .collect::<Vec<_>>()
    });

    let filters = vec!["all", "active", "done"];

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
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                <For
                    each=move || filters.clone