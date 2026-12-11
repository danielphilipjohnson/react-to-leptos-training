use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![
        Item { id: 0, text: "Alpha".to_string() },
        Item { id: 1, text: "Beta".to_string() },
    ]);

    let (editing, set_editing) = signal::<Option<usize>>(None);
    let (draft, set_draft) = signal("");

    let save = move |_| {
        let id = editing.get().unwrap();
        let new_text = draft.get();
        set_items.update(|xs| {
            xs.iter_mut().for_each(|x| {
                if x.id == id {
                    x.text = new_text.clone();
                }
            });
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.get() key=|item| item.id children=move |item| {
                view! {
                    <li>
                        {move || {
                            if let Some(edit_id) = editing.get() {
                                if edit_id == item.id {
                                    view! {
                                        <span>
                                            <input
                                                class="rounded border border-slate-300 px-2 py-1"
                                                prop:value=move || draft.get()
                                                on:input=move |ev| set_draft.set(target_value(&ev))
                                            />
                                            <button
                                                class="ml-2 text-green-700"
                                                on:click=save
                                            >
                                                Save
                                            </button>
                                        </span>
                                    }
                                } else {
                                    view! {
                                        <span>{item.text}</span>
                                    }
                                }
                            } else {
                                view! {
                                    <span>
                                        {item.text}
                                        <button
                                            class="ml-2 text-slate-500 underline"
                                            on:click=move |_| {
                                                set_editing.set(Some(item.id));
                                                set_draft.set(item.text.clone());
                                            }
                                        >
                                            Edit
                                        </button>
                                    </span>
                                }
                            }
                        }}
                    </li>
                }
            } />
        </ul>
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: usize,
    pub text: String,
}