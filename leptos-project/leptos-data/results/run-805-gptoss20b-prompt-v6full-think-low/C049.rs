use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![(0u32, "Alpha".to_string()), (1u32, "Beta".to_string())]);
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());

    let save = move |id: u32| {
        let new_text = draft.get();
        set_items.update(|xs| {
            for x in xs.iter_mut() {
                if x.0 == id {
                    x.1 = new_text.clone();
                }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For
                each=move || items.get()
                key=|it| it.0
                children=move |it| {
                    let it_id = it.0;
                    let it_text = it.1.clone();
                    let editing_val = editing.get();
                    view! {
                        <li>
                            <Show
                                when=move || editing_val == it_id
                                fallback=move || {
                                    view! {
                                        <span>
                                            {it_text.clone()}
                                            <button
                                                class="ml-2 text-slate-500 underline"
                                                on:click=move |_| {
                                                    set_editing.set(it_id);
                                                    set_draft.set(it_text.clone());
                                                }
                                            >
                                                Edit
                                            </button>
                                        </span>
                                    }
                                }
                            >
                                <span>
                                    <input
                                        class="rounded border border-slate-300 px-2 py-1"
                                        value=move || draft.get()
                                        on:input=move |ev| {
                                            set_draft.set(event_target_value(&ev));
                                        }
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