use:: { signal, create_signal, create_memo, move_effect };
use_leptos::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let items = create_signal(vec![Item { id: 0, text: "Alpha".to_string() }, Item { id: 1, text: "Beta".to_string() }]);
    let editing_id = create_signal::<Option<usize>>(None);
    let draft = create_signal(String::new());

    move_effect(move || {
        if let Some(id) = *editing_id.get_unchecked() {
            let items = items.get();
            let item = &items[id];
            draft.set(item.text.clone());
        } else {
            draft.set(String::new());
        }
    });

    let save = move |_| {
        if let Some(id) = *editing_id.get_unchecked() {
            let mut items = items.get();
            items[id].text = draft.get().clone();
            items.set(items);
            editing_id.set(None);
        }
    };

    let edit = move |_| {
        if let Some(id) = *editing_id.get_unchecked() {
            return;
        }
        editing_id.set(Some(id));
    };

    view! {
        <ul class="list-disc pl-5">
            {move || items.map(|item| {
                let id = item.id;
                let text = &item.text;
                let is_editing = *editing_id.get() == Some(id);

                view! {
                    <li key={id}>
                        {if is_editing {
                            view! {
                                <span>
                                    <input
                                        class="rounded border border-slate-300 px-2 py-1"
                                        value=draft.get()
                                        on:input=move |e| draft.set(e.value())
                                    />
                                    <button
                                        class="ml-2 text-green-700"
                                        on:click=save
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
                                        on:click=move |_| edit()
                                    >
                                        "Edit"
                                    </button>
                                </span>
                            }
                        }}
                    </li>
                }
            })}
        </ul>
    }
}

#[derive(Clone, Debug)]
struct Item {
    id: usize,
    text: String,
}