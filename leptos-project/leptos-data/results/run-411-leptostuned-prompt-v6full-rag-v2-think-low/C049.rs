use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let items = vec![(0, "Alpha".to_string()), (1, "Beta".to_string())];
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.clone()
                 key=|it| it.0
                 children=move |(id, text)| {
                     let id_editing = editing.get();
                     let draft_text = draft.get().clone();
                     view! {
                         <li>
                             {if id_editing == Some(id) {
                                 view! {
                                     <span>
                                         <input class="rounded border border-slate-300 px-2 py-1"
                                                prop:value=move || draft_text.clone()
                                                on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                         <button class="ml-2 text-green-700" on:click=move |_| {
                                             set_items.update(|v| v.iter_mut().find(|x| x.0 == id).map(|x| x.1 = draft_text.clone()).unwrap());
                                             set_editing.set(None);
                                         }>"Save"</button>
                                     </span>
                                 }
                             } else {
                                 view! {
                                     <span>
                                         {text}
                                         <button class="ml-2 text-slate-500 underline" on:click=move |_| {
                                             set_editing.set(Some(id));
                                             set_draft.set(text.clone());
                                         }>"Edit"</button>
                                     </span>
                                 }
                             }}
                         </li>
                     }
                 } />
        </ul>
    }
}
