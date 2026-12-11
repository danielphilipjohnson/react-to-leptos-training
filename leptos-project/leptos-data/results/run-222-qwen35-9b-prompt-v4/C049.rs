use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![Item { id: 0, text: "Alpha".to_string() }, Item { id: 1, text: "Beta".to_string() }]);
    let (editing, set_editing) = signal::<Option<usize>>(None);
    let (draft, set_draft) = signal("");

    let save = move |id: usize| {
        set_items.update(|xs| {
            xs.iter_mut().for_each(|x| {
                if x.id == id {
                    *x.text = draft.get().clone();
                }
            });
            xs.clone()
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.get() key=|item| item.id children=move |item| {
                view! {
                    <li>
                        {editing == Some(item.id)
                            .then_some(
                                view! {
                                    <span>
                                        <input
                                            class="rounded border border-slate-300 px-2 py-1"
                                            prop:value=move || draft.get()
                                            on:input=move |ev| set_draft.set(event_target_value(&ev))
                                        />
                                        <button class="ml-2 text-green-700" on:click=move |_| save(item.id)>
                                            Save
                                        </button>
                                    </span>
                                }
                            )
                        }
                        {editing != Some(item.id)
                            .then_some(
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
                            )
                        }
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