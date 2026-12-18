use leptos::prelude::*;

#[component]
pub fn ShowFallbackEdit() -> impl IntoView {
    let (items, set_items) = signal(vec![
        (0u32, "Apple".to_string()),
        (1u32, "Banana".to_string()),
        (2u32, "Cherry".to_string()),
    ]);
    let (editing_id, set_editing_id) = signal(Option::<u32>::None);
    let (draft, set_draft) = signal(String::new());

    view! {
        <ul class="list-none pl-0">
            <For each=move || items.get()
                 key=|item| item.0
                 children=move |(id, text)| {
                     let is_editing = Memo::new(move |_| editing_id.get() == Some(id));
                     view! {
                         <li class="flex items-center gap-2 py-1">
                             <Show when=move || is_editing.get()
                                   fallback=move || {
                                       let text_display = text.clone();
                                       let text_for_edit = text.clone();
                                       view! {
                                           <span class="text-slate-700">{text_display}</span>
                                           <button class="ml-auto rounded bg-slate-200 px-2 py-1 text-sm"
                                                   on:click=move |_| {
                                                       set_editing_id.set(Some(id));
                                                       set_draft.set(text_for_edit.clone());
                                                   }>
                                               "Rename"
                                           </button>
                                       }
                                   }>
                                 <input class="rounded border border-slate-300 px-2 py-1"
                                        prop:value=move || draft.get()
                                        on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                 <button class="rounded bg-slate-900 px-2 py-1 text-sm text-white"
                                         on:click=move |_| {
                                             let d = draft.get();
                                             set_items.update(|list| {
                                                 for item in list.iter_mut() {
                                                     if item.0 == id { item.1 = d.clone(); }
                                                 }
                                             });
                                             set_editing_id.set(None);
                                         }>
                                     "Save"
                                 </button>
                                 <button class="rounded bg-slate-200 px-2 py-1 text-sm"
                                         on:click=move |_| set_editing_id.set(None)>
                                     "Cancel"
                                 </button>
                             </Show>
                         </li>
                     }
                 } />
        </ul>
    }
}
