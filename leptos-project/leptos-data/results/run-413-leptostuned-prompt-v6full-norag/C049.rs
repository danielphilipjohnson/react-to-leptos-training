use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![
        (0, "Alpha".to_string()),
        (1, "Beta".to_string()),
    ]);
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal("");

    let save = move |id: u32| {
        set_items.update(|v| {
            for it in v.iter_mut() {
                if it.0 == id {
                    it.1 = draft.get().clone();
                }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            {For::new(move |f| items.get().iter().enumerate())
                .key(|(i, _)| i)
                .fallback(|| view! { <li>"Loading..."</li> })
                .children(move |(i, it)| {
                    let editing_clone = editing.get();
                    let draft_clone = draft.get().clone();
                    view! {
                        <li>
                            if editing_clone == Some(it.0) {
                                view! {
                                    <span>
                                        <input class="rounded border border-slate-300 px-2 py-1"
                                               prop:value=move || draft_clone.clone()
                                               on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                        <button class="ml-2 text-green-700"
                                                on:click=move |_| save(it.0)>
                                            "Save"
                                        </button>
                                    </span>
                                }
                            } else {
                                view! {
                                    <span>
                                        {&it.1}
                                        <button class="ml-2 text-slate-500 underline"
                                                on:click=move |_| {
                                                    set_editing.set(Some(it.0));
                                                    set_draft.set(it.1.clone());
                                                }>
                                            "Edit"
                                        </button>
                                    </span>
                                }
                            }
                        </li>
                    }
                })}
        </ul>
    }
}
