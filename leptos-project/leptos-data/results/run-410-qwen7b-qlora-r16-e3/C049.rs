use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![
        (0, "Alpha".to_string()),
        (1, "Beta".to_string()),
    ]);
    let (editing, set_editing) = signal(None::<usize>);
    let (draft, set_draft) = signal(String::new());

    let save = move |id: usize| {
        set_items.update(|v| {
            for it in v.iter_mut() {
                if it.0 == id {
                    it.1 = draft.get();
                }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.get() key=|i| i.0 children=move |(id, text)| {
                let editing_id = editing.get();
                let edit = move |_| set_editing.set(Some(id));
                let save = move |_| save(id);
                view! {
                    <li>
                        {if editing_id == Some(id) {
                            view! {
                                <span>
                                    <input class="rounded border border-slate-300 px-2 py-1"
                                           prop:value=move || draft.get()
                                           on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                    <button class="ml-2 text-green-700" on:click=save>"Save"</button>
                                </span>
                            }
                        } else {
                            view! {
                                <span>
                                    {text}
                                    <button class="ml-2 text-slate-500 underline" on:click=edit>"Edit"</button>
                                </span>
                            }
                        }}
                    </li>
                }
            } />
        </ul>
    }
}
