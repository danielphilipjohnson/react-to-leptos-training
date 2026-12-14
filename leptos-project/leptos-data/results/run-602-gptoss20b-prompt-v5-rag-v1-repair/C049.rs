use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![(0u32, "Alpha".to_string()), (1u32, "Beta".to_string())]);
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());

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
            <For each=move || items.get()
                 key=|it| it.0
                 children=move |(id, text)| {
                     let id_clone = id;
                     let text_clone = text.clone();
                     view! {
                         <li>
                             <Show when=move || editing.get() == Some(id_clone)
                                   fallback=move || {
                                       let text_fallback = text_clone.clone();
                                       view! {
                                           <span>
                                               {text_fallback}
                                               <button class="ml-2 text-slate-500 underline"
                                                       on:click=move |_| {
                                                           set_editing.set(Some(id_clone));
                                                           set_draft.set(text_fallback.clone());
                                                       }>
                                                   "Edit"
                                               </button>
                                           </span>
                                       }
                                   }>
                                 <span>
                                     <input class="rounded border border-slate-300 px-2 py-1"
                                            prop:value=move || draft.get()
                                            on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                     <button class="ml-2 text-green-700"
                                             on:click=move |_| save(id_clone)>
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