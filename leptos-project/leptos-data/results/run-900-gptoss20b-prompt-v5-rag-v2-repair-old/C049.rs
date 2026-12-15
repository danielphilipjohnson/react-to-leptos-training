use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![(0u32, "Alpha".to_string()), (1u32, "Beta".to_string())]);
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());

    let save = move |id: u32| {
        let d = draft.get();
        set_items.update(|v| {
            for it in v.iter_mut() {
                if it.0 == id {
                    it.1 = d.clone();
                }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.get()
                 key=|t| t.0
                 children=move |(id, text)| {
                     let edit_id = id;
                     let text_clone = text.clone();
                     let text_clone_for_edit = text_clone.clone();
                     view! {
                         <li>
                             <Show when=move || editing.get() == Some(edit_id)
                                   fallback=move || view! { {text_clone.clone()} }.into_any()>
                                 <span>
                                     <input class="rounded border border-slate-300 px-2 py-1"
                                            prop:value=move || draft.get()
                                            on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                     <button class="ml-2 text-green-700"
                                             on:click=move |_| save(edit_id)>
                                         "Save"
                                     </button>
                                 </span>
                             </Show>
                             <Show when=move || editing.get() != Some(edit_id)
                                   fallback=move || view! {}.into_any()>
                                 <span>
                                     {text_clone.clone()}
                                     <button class="ml-2 text-slate-500 underline"
                                             on:click=move |_| {
                                                 set_editing.set(Some(edit_id));
                                                 set_draft.set(text_clone_for_edit.clone());
                                             }>
                                         "Edit"
                                     </button>
                                 </span>
                             </Show>
                         </li>
                     }
                 } />
        </ul>
    }
}