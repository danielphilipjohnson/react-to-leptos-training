use leptos::prelude::*;

#[derive(Clone)]
struct Item {
    id: i32,
    text: String,
}

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![
        Item { id: 0, text: "Alpha".to_string() },
        Item { id: 1, text: "Beta".to_string() },
    ]);
    let (editing, set_editing) = signal(None::<i32>);
    let (draft, set_draft) = signal(String::new());

    let set_items = set_items.clone();
    let set_editing = set_editing.clone();
    let set_draft = set_draft.clone();
    let