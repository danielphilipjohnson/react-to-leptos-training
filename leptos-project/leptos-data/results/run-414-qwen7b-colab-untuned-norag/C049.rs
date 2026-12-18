```rust
use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![
        Item { id: 0, text: "Alpha".to_string() },
        Item { id: 1, text: "Beta".to_string() },
    ]);
    let (editing, set_editing) = signal(None::<i32>);
    let (draft, set_draft) = signal("".to_string());

    let save = move |id: i32| {
        set_items.update(|xs| {
            for item in xs.iter_mut() {
                if item.id == id {
                    item.text = draft.get().clone();
                }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.get() key=|item| item.id children=move |item| view! {
                <li>
                    {if editing.get() == Some(item.id) {
                        view! {
                            <span>
                                <input
                                    class="rounded border border-slate-300 px-2 py-1"
                                    value=move || draft.get().clone()
                                    on:input=move |ev| set_draft.set(event_target_value(&ev))
                                />
                                <button class="ml-2 text-green-700" on:click=move |_| save(item.id)>
                                    Save
                                </button>
                            </span>
                        }
                    } else {
                        view! {
                            <span>
                                {&item.text}
                                <button class="ml-2 text-slate-500 underline" on:click=move |_| {
                                    set_editing.set(Some(item.id));
                                    set_draft.set(item.text.clone());
                                }>
                                    Edit
                                </button>
                            </span>
                        }
                    }
                </li>
            }/>
        </ul>
    }
}

struct Item {
    id: i32,
    text: String,
}
```