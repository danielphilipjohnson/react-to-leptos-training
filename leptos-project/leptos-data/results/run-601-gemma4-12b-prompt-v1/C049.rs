```rust
use leptos::*;

#[derive(Clone, Debug, PartialEq)]
struct Item {
    id: usize,
    text: String,
}

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = create_signal(vec![
        Item { id: 0, text: "Alpha".to_string() },
        Item { id: 1, text: "Beta".to_string() },
    ]);
    let (editing, set_editing) = create_signal::<Option<usize>>(None);
    let (draft, set_draft) = create_signal(String::new());

    let save = move |id: usize| {
        set_items.update(|xs| {
            for x in xs.iter_mut() {
                if x.id == id {
                    x.text = draft.get().clone();
                }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For
                each=move || items.get()
                key=|it: Item| it.id
                children=move |it: Item| {
                    let is_editing = editing.get() == Some(it.id);
                    
                    view! {
                        <li>
                            <span>
                                {move || if is_editing {
                                    view! {
                                        <input
                                            class="rounded border border-slate-300 px-2 py-1"
                                            prop:value=draft
                                            on:input=move |ev| {
                                                set_draft.set(event_target_value(&ev));
                                            }
                                        />
                                        <button 
                                            class="ml-2 text-green-700" 
                                            on:click=move |_| save(it.id)
                                        >
                                            "Save"
                                        </button>
                                    }
                                } else {
                                    view! {
                                        {it.text}
                                        <button
                                            class="ml-2 text-slate-500 underline"
                                            on:click=move |_| {
                                                set_editing.set(Some(it.id));
                                                set_draft.set(it.text.clone());
                                            }
                                        >
                                            "Edit"
                                        </button>
                                    }
                                }
                            }
                        </span>
                    }
                }
            />
        </ul>
    }
}
```