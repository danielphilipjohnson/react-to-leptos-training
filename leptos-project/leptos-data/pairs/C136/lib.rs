use leptos::prelude::*;
use std::time::Duration;

#[derive(Clone, PartialEq)]
struct Item {
    id: u32,
    text: String,
    likes: i32,
    liked: bool,
}

#[component]
pub fn OptimisticToggle() -> impl IntoView {
    let (items, set_items) = signal(vec![
        Item { id: 0, text: "Leptos is fast".to_string(), likes: 12, liked: false },
        Item { id: 1, text: "Rust is safe".to_string(), likes: 8, liked: false },
        Item { id: 2, text: "WASM is the future".to_string(), likes: 5, liked: false },
    ]);
    let (error, set_error) = signal(String::new());
    let (fail_next, set_fail_next) = signal(false);

    let toggle_like = move |id: u32| {
        let items_snapshot = items.get();
        let item = match items_snapshot.iter().find(|i| i.id == id) {
            Some(i) => i.clone(),
            None => return,
        };
        let new_liked = !item.liked;
        let delta = if new_liked { 1 } else { -1 };

        set_items.update(|list| {
            for i in list.iter_mut() {
                if i.id == id {
                    i.liked = new_liked;
                    i.likes += delta;
                }
            }
        });

        let should_fail = fail_next.get();
        set_fail_next.set(!should_fail);

        if let Ok(_handle) = set_timeout(move || {
            if should_fail {
                set_items.update(|list| {
                    for i in list.iter_mut() {
                        if i.id == id {
                            i.liked = !new_liked;
                            i.likes -= delta;
                        }
                    }
                });
                set_error.set(format!("Failed to update \"{}\"", item.text));
                if let Ok(_h) = set_timeout(move || set_error.set(String::new()), Duration::from_secs(3)) {}
            }
        }, Duration::from_secs(1)) {}
    };

    view! {
        <div>
            <Show when=move || !error.get().is_empty()>
                <p class="mb-2 rounded bg-red-100 px-3 py-1.5 text-sm text-red-700">
                    {error}
                </p>
            </Show>
            <ul class="list-none pl-0">
                <For each=move || items.get()
                     key=|item| item.id
                     children=move |item| {
                         let item_id = item.id;
                         view! {
                             <li class="flex items-center gap-2 py-1">
                                 <span class="text-slate-700">{item.text.clone()}</span>
                                 <button class=move || {
                                     let liked = items.get().iter().find(|i| i.id == item_id).map(|i| i.liked).unwrap_or(false);
                                     if liked {
                                         "ml-auto rounded bg-red-500 px-2 py-1 text-sm text-white"
                                     } else {
                                         "ml-auto rounded bg-slate-200 px-2 py-1 text-sm"
                                     }
                                 }
                                 on:click=move |_| toggle_like(item_id)>
                                     "♥ " {move || items.get().iter().find(|i| i.id == item_id).map(|i| i.likes).unwrap_or(0)}
                                 </button>
                             </li>
                         }
                     } />
            </ul>
        </div>
    }
}
