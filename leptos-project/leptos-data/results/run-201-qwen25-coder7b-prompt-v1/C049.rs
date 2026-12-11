```rust
use leptos::*;

#[derive(Clone)]
struct Item {
    id: u32,
    text: String,
}

#[component]
fn EditableList(cx: Scope) -> Element {
    let (items, set_items) = create_signal(cx, vec![
        Item { id: 0, text: "Alpha".to_string() },
        Item { id: 1, text: "Beta".to_string() },
    ]);
    let (editing, set_editing) = create_signal(cx, None::<u32>);
    let (draft, set_draft) = create_signal(cx, "".to_string());

    let save = move |id: u32| {
        set_items.update(|xs| {
            xs.iter_mut()
                .find(|x| x.id == id)
                .map(|x| x.text = draft.get_untracked().clone());
        });
        set_editing.set(None);
    };

    view! { cx,
        <ul class="list-disc pl-5">
            {items.get().iter().map(|it| {
                view! { cx,
                    <li key=it.id>
                        {if editing.get() == Some(it.id) {
                            view! { cx,
                                <span>
                                    <input
                                        class="rounded border border-slate-300 px-2 py-1"
                                        value=draft.get_untracked()
                                        on:input=move |ev| set_draft.set(event_target_value(&ev))
                                    />
                                    <button class="ml-2 text-green-700" on:click=move |_| save(it.id)>
                                        Save
                                    </button>
                                </span>
                            }
                        } else {
                            view! { cx,
                                <span>
                                    {&it.text}
                                    <button class="ml-2 text-slate-500 underline" on:click=move |_| {
                                        set_editing.set(Some(it.id));
                                        set_draft.set(it.text.clone());
                                    }>
                                        Edit
                                    </button>
                                </span>
                            }
                        }}
                    </li>
                }
            }).collect::<Vec<_>>()}
        </ul>
    }
}
```