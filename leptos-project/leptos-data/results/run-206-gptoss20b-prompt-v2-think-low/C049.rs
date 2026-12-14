use leptos::prelude::*;

#[derive(Clone, PartialEq)]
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
        set_items.update(|xs| {
            xs.iter_mut()
                .find(|x| x.id == id)
                .map(|x| x.text = draft.get().clone());
        });
        set_editing.set(None);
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
                                                value=draft.get()
                                                on:input=move |ev| {
                                                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                                                    set_draft.set(input.value());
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
                                                    set_editing.set(Some(it.id));
                                                    set_draft.set(it.text.clone());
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