use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct Note {
    id: u32,
    title: String,
    body: String,
}

#[component]
pub fn DraftNotes() -> impl IntoView {
    let (notes, set_notes) = signal(Vec::<Note>::new());
    let (selected_id, set_selected_id) = signal(Option::<u32>::None);
    let (draft, set_draft) = signal(String::new());
    let (next_id, set_next_id) = signal(0u32);

    Effect::new(move |_| {
        let ns = notes.get();
        if let Ok(Some(storage)) = window().local_storage() {
            let serialized = ns.iter()
                .map(|n| format!("{}:{}:{}", n.id, n.title, n.body))
                .collect::<Vec<_>>()
                .join("\n");
            let _ = storage.set_item("draft-notes", &serialized);
        }
    });

    let selected = Memo::new(move |_| {
        let sid = selected_id.get();
        notes.get().iter().find(|n| Some(n.id) == sid).cloned()
    });

    view! {
        <div class="flex gap-4">
            <div class="w-48">
                <button class="mb-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| {
                            let id = next_id.get();
                            set_next_id.update(|n| *n += 1);
                            let title = format!("Note {}", notes.get().len() + 1);
                            set_notes.update(|ns| ns.push(Note { id, title, body: String::new() }));
                            set_selected_id.set(Some(id));
                            set_draft.set(String::new());
                        }>
                    "New Note"
                </button>
                <ul class="list-none pl-0">
                    <For each=move || notes.get()
                         key=|n| n.id
                         children=move |n| {
                             let id = n.id;
                             let title = n.title.clone();
                             view! {
                                 <li>
                                     <button class=move || if selected_id.get() == Some(id) {
                                         "block w-full rounded bg-slate-200 px-2 py-1 text-left"
                                     } else {
                                         "block w-full px-2 py-1 text-left text-slate-700"
                                     }
                                     on:click=move |_| {
                                         set_selected_id.set(Some(id));
                                         let body = notes.get().iter().find(|n| n.id == id).map(|n| n.body.clone()).unwrap_or_default();
                                         set_draft.set(body);
                                     }>
                                         {title.clone()}
                                     </button>
                                 </li>
                             }
                         } />
                </ul>
            </div>
            <div class="flex-1">
                <Show when=move || selected.get().is_some()
                      fallback=move || view! { <p class="text-slate-500">"No note selected"</p> }>
                    {move || selected.get().map(|n| view! {
                        <div>
                            <textarea class="w-full rounded border border-slate-300 p-2"
                                      rows=6
                                      prop:value=move || draft.get()
                                      on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                            <div class="mt-2">
                                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                                        on:click=move |_| {
                                            let sid = selected_id.get();
                                            let body = draft.get();
                                            set_notes.update(|ns| {
                                                for note in ns.iter_mut() {
                                                    if Some(note.id) == sid { note.body = body.clone(); }
                                                }
                                            });
                                        }>
                                    "Save"
                                </button>
                                <button class="ml-2 rounded bg-slate-200 px-3 py-1.5"
                                        on:click=move |_| {
                                            let sid = selected_id.get();
                                            set_notes.update(|ns| ns.retain(|n| Some(n.id) != sid));
                                            set_selected_id.set(None);
                                            set_draft.set(String::new());
                                        }>
                                    "Delete"
                                </button>
                            </div>
                        </div>
                    })}
                </Show>
            </div>
        </div>
    }
}
