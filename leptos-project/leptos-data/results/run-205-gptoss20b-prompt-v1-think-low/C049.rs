use leptos::*;

#[derive(Clone, PartialEq)]
struct Item {
    id: i32,
    text: String,
}

#[component]
pub fn EditableList() -> impl IntoView {
    let items = use_state(|| {
        vec![
            Item { id: 0, text: "Alpha".to_string() },
            Item { id: 1, text: "Beta".to_string() },
        ]
    });
    let editing = use_state::<Option<i32>>(|| None);
    let draft = use_state(|| "".to_string());

    let save = move |id: i32| {
        items.update(|xs| {
            xs.iter()
                .map(|x| if x.id == id { Item { id, text: draft.get().clone() } } else { x.clone() })
                .collect()
        });
        editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            {items
                .get()
                .iter()
                .map(|it| {
                    let it = it.clone();
                    view! {
                        <li key=it.id>
                            {move || {
                                if editing.get() == Some(it.id) {
                                    view! {
                                        <span>
                                            <input
                                                class="rounded border border-slate-300 px-2 py-1"
                                                type="text"
                                                value=draft.get()
                                                on:input=move |ev| {
                                                    let val = event_target_value(&ev);
                                                    draft.set(val);
                                                }
                                            />
                                            <button
                                                class="ml-2 text-green-700"
                                                on:click=move |_| save(it.id)
                                            >
                                                "Save"
                                            </button>
                                        </span>
                                    }
                                } else {
                                    view! {
                                        <span>
                                            {it.text}
                                            <button
                                                class="ml-2 text-slate-500 underline"
                                                on:click=move |_| {
                                                    editing.set(Some(it.id));
                                                    draft.set(it.text.clone());
                                                }
                                            >
                                                "Edit"
                                            </button>
                                        </span>
                                    }
                                }
                            }}
                        </li>
                    }
                })
                .collect::<Vec<_>>()}
        </ul>
    }
}