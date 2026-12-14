use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    #[derive(Clone, Debug)]
    struct Item {
        id: u32,
        text: String,
    }

    let (items, set_items) = signal(Vec::<Item>::new());
    let (editing, set_editing) = signal<Option<u32>>(None);
    let (draft, set_draft) = signal(String::new());

    // Initialize items
    set_items.set(vec![
        Item { id: 0, text: "Alpha".to_string() },
        Item { id: 1, text: "Beta".to_string() },
    ]);

    let save = move |id: u32| {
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
                key=|it| it.id
                children=move |it| {
                    let id = it.id;
                    let text = it.text.clone();
                    view! {
                        <li>
                            {move || {
                                if editing.get() == Some(id) {
                                    view! {
                                        <span>
                                            <input
                                                class="rounded border border-slate-300 px-2 py-1"
                                                prop:value=move || draft.get()
                                                on:input=move |ev| set_draft.set(event_target_value(&ev))
                                            />
                                            <button
                                                class="ml-2 text-green-700"
                                                on:click=move |_| save(id)
                                            >
                                                "Save"
                                            </button>
                                        </span>
                                    }
                                } else {
                                    view! {
                                        <span>
                                            {text}
                                            <button
                                                class="ml-2 text-slate-500 underline"
                                                on:click=move |_| {
                                                    set_editing.set(Some(id));
                                                    set_draft.set(text.clone());
                                                }
                                            >
                                                "Edit"
                                            </button>
                                        </span>
                                    }
                                }
                            } }
                        </span>
                    }
                } />
            </For>
        </ul>
    }
}