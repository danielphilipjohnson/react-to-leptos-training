use leptos::prelude::*;

#[derive(Clone)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[derive(Clone, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}

#[component]
pub fn MiniTodo() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (filter, set_filter) = signal(Filter::All);
    let (next_id, set_next_id) = signal(0usize);

    let add = move || {
        let t = text.get().trim().to_string();
        if t.is_empty() {
            return;
        }
        set_todos.update(|ts| {
            let mut new = ts.clone();
            new.push(Todo {
                id: next_id.get(),
                text: t,
                done: false,
            });
            new
        });
        set_text.set(String::new());
        set_next_id.update(|v| *v += 1);
    };

    let visible = Memo::new(move |_| {
        let f = filter.get();
        todos
            .get()
            .iter()
            .filter(|t| match f {
                Filter::All => true,
                Filter::Done => t.done,
                Filter::Active => !t.done,
            })
            .cloned()
            .collect::<Vec<_>>()
    });

    view! {
        <div>
            