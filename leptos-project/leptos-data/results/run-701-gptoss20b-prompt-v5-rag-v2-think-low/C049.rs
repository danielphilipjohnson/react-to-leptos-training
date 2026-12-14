use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let (items, set_items) = signal(vec![(0u32, "Alpha".to_string()), (1u32, "Beta".to_string())]);
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());

    let save = move |id: u32| {
        let d = draft.get();
        set_items.update(|v| {
            for t in v.iter_mut() {
                if t.0 == id {
                    t.1 = d.clone();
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
                     let id_view = id.clone();
                     let text_view = text.clone();
                     view! {
                         <li>
                             <Show when=move || editing.get() == Some(id)
                                   fallback=move || view! { {text_view.clone()} }.into_any()>
                                 {view! {
                                     <span>
                                         <input class="rounded border border-slate-300 px-2 py-1"
                                                prop:value=move || draft.get()
                                                on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                         <button class="ml-2 text-green-700"
                                                 on:click=move |_| save(id_view.clone())>
                                             "Save"
                                         </button>
                                     </span>
                                 }.into_any()}
                             </Show>
                             <Show when=move || editing.get() != Some(id)
                                   fallback=move || view! { }.into_any()>
                                 {view! {
                                     <span>
                                         {text_view.clone()}
                                         <button class="ml-2 text-slate-500 underline"
                                                 on:click=move |_| {
                                                     set_editing.set(Some(id_view.clone()));
                                                     set_draft.set(text_view.clone());
                                                 }>
                                             "Edit"
                                         </button>
                                     </span>
                                 }.into_any()}
                             </Show>
                         </li>
                     }
                 } />
        </ul>
    }
}