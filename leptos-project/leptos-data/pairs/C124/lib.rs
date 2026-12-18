use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct Item {
    id: u32,
    text: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Inbox,
    Archive,
    Trash,
}

#[component]
pub fn TabsWithBadge() -> impl IntoView {
    let (tab, set_tab) = signal(Tab::Inbox);
    let (inbox, set_inbox) = signal(vec![
        Item { id: 0, text: "Welcome email".to_string() },
        Item { id: 1, text: "Invoice #123".to_string() },
        Item { id: 2, text: "Team update".to_string() },
    ]);
    let (archive, set_archive) = signal(Vec::<Item>::new());
    let (trash, set_trash) = signal(Vec::<Item>::new());

    let inbox_count = Memo::new(move |_| inbox.get().len());
    let archive_count = Memo::new(move |_| archive.get().len());
    let trash_count = Memo::new(move |_| trash.get().len());

    let current_items = Memo::new(move |_| match tab.get() {
        Tab::Inbox => inbox.get(),
        Tab::Archive => archive.get(),
        Tab::Trash => trash.get(),
    });

    view! {
        <div>
            <div class="flex gap-2 border-b border-slate-300">
                <button class=move || if tab.get() == Tab::Inbox {
                    "border-b-2 border-slate-900 px-3 py-2 font-semibold text-slate-900"
                } else {
                    "px-3 py-2 text-slate-500"
                }
                on:click=move |_| set_tab.set(Tab::Inbox)>
                    "Inbox (" {inbox_count} ")"
                </button>
                <button class=move || if tab.get() == Tab::Archive {
                    "border-b-2 border-slate-900 px-3 py-2 font-semibold text-slate-900"
                } else {
                    "px-3 py-2 text-slate-500"
                }
                on:click=move |_| set_tab.set(Tab::Archive)>
                    "Archive (" {archive_count} ")"
                </button>
                <button class=move || if tab.get() == Tab::Trash {
                    "border-b-2 border-slate-900 px-3 py-2 font-semibold text-slate-900"
                } else {
                    "px-3 py-2 text-slate-500"
                }
                on:click=move |_| set_tab.set(Tab::Trash)>
                    "Trash (" {trash_count} ")"
                </button>
            </div>
            <div class="mt-2">
                <Show when=move || current_items.get().is_empty()
                      fallback=move || view! {
                          <ul class="list-none pl-0">
                              <For each=move || current_items.get()
                                   key=|item| item.id
                                   children=move |item| {
                                       let item_id = item.id;
                                       view! {
                                           <li class="flex items-center gap-2 py-1">
                                               <span class="text-slate-700">{item.text.clone()}</span>
                                               <Show when=move || tab.get() == Tab::Inbox>
                                                   <button class="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
                                                           on:click=move |_| {
                                                               let moved = inbox.get().iter().find(|i| i.id == item_id).cloned();
                                                               if let Some(it) = moved {
                                                                   set_inbox.update(|list| list.retain(|i| i.id != item_id));
                                                                   set_archive.update(|list| list.push(it));
                                                               }
                                                           }>
                                                       "Archive"
                                                   </button>
                                               </Show>
                                           </li>
                                       }
                                   } />
                          </ul>
                      }>
                    <p class="text-slate-500">"No items"</p>
                </Show>
            </div>
        </div>
    }
}
