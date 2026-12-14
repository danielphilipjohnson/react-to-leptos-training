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

    view! {
        <ul class="list-disc pl-5">
            <For
                each=move || items.get()
                key=|item| item.id
                children=move |item| {
                    view! {
                        <li key=item.id>
                            <Show
                                when=move || editing.get() == Some(item.id)
                                fallback=|| view! {
                                    <span>
                                        {item.text}
                                        <button
                                            class="ml-2 text-slate-500 underline"
                                            on:click=move || {
                                                set_editing.set(Some(item.id));
                                                set_draft.set(item.text.clone());
                                            }
                                        >
                                            Edit
                                        </button>
                                    </span>
                                }
                            >
                                <span>
                                    <input
                                        class="rounded border border-slate-300 px-2 py-1"
                                        prop:value=move || draft.get()
                                        on:input=move |ev| set_draft.set(event_target_value(&ev))
                                    />
                                    <button
                                        class="ml-2 text-green-700"
                                        on:click=move || {
                                            let id = item.id;
                                            let new_text = draft.get().clone();
                                            set_items.update(|xs| {
                                                *xs = xs
                                                    .iter()
                                                    .map(|x| {
                                                        if x.id == id {
                                                            Item { id: x.id, text: new_text.clone() }
                                                        } else {
                                                            x.clone()
                                                        }
                                                    })
                                                    .collect();
                                            });
                                            set_editing.set(None);
                                        }
                                    >
                                        Save
                                    </button>
                                </span>
                            </Show>
                        </li>
                    }
                }
            />
        </ul>
    }
}