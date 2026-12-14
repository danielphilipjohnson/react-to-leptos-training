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

    let save = move |id: i32| {
        let draft_val = draft.get();
        set_items.update(|xs| {
            if let Some(item) = xs.iter_mut().find(|x| x.id == id) {
                item.text = draft_val.clone();
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For
                each=move || items.get()
                key=|it| it.id
                children=move |it| {
                    let it_id = it.id;
                    let it_text = it.text.clone();
                    view! {
                        <li>
                            <Show
                                when=move || editing.get() == Some(it_id)
                                fallback=|| view! {
                                    <span>
                                        {it_text}
                                        <button
                                            class="ml-2 text-slate-500 underline"
                                            on:click=move |_| {
                                                set_editing.set(Some(it_id));
                                                set_draft.set(it_text.clone());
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
                                        value=move || draft.get()
                                        on:input=move |ev| set_draft.set(event_target_value(&ev))
                                    />
                                    <button
                                        class="ml-2 text-green-700"
                                        on:click=move |_| save(it_id)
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