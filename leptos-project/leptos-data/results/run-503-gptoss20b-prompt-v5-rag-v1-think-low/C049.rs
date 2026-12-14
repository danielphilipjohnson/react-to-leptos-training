use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    #[derive(Clone, PartialEq)]
    struct Item { id: u32, text: String }

    let (items, set_items) = signal(vec![
        Item { id: 0, text: "Alpha".to_string() },
        Item { id: 1, text: "Beta".to_string() },
    ]);
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());

    let save = move |id: u32| {
        let d = draft.get();
        set_items.update(|v| {
            for it in v.iter_mut() {
                if it.id == id {
                    it.text = d.clone();
                }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.get()
                 key=|it| it.id
                 children=move |it| {
                     let id = it.id;
                     let text = it.text.clone();
                     view! {
                         <li>
                             <Show when=move || editing.get() == Some(id)
                                   fallback=move || view! {
                                       <span>
                                           {text}
                                           <button class="ml-2 text-slate-500 underline"
                                                   on:click=move |_| {
                                                       set_editing.set(Some(id));
                                                       set_draft.set(text.clone());
                                                   }>
                                               "Edit"
                                           </button>
                                       </span>
                                   }>
                                 <span>
                                     <input class="rounded border border-slate-300 px-2 py-1"
                                            prop:value=move || draft.get()
                                            on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                     <button class="ml-2 text-green-700"
                                             on:click=move |_| save(id)>
                                         "Save"
                                     </button>
                                 </span>
                             </Show>
                         </li>
                     }
                 } />
        </ul>
    }
}