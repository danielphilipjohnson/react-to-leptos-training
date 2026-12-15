```rust
use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
    let items = vec![(0, "Alpha".to_string()), (1, "Beta".to_string())];
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());

    let save = move |id: u32| {
        set_items.update(|v| {
            for item in v.iter_mut() {
                if item.0 == id { item.1 = draft.get().clone(); }
            }
        });
        set_editing.set(None);
    };

    view! {
        <ul class="list-disc pl-5">
            <For each=move || items.clone()
                 key=|item| item.0
                 children=move |(id, text)| {
                     let text_view = text.clone();
                     let draft_view = draft.clone();
                     view! {
                         <li>
                             <Show when=move || editing.get() == Some(id)
                                   fallback=move || view! { {text_view.clone()} }.into_any()>
                                 {view! {
                                     <span>
                                         <input class="rounded border border-slate-300 px-2 py-1"
                                                prop:value=move || draft_view.get()
                                                on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                         <button class="ml-2 text-green-700" on:click=move |_| save(id)>
                                             "Save"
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
```