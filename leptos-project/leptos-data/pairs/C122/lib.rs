use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct Item {
    id: u32,
    name: String,
    tags: Vec<String>,
}

#[component]
pub fn TagFilterBar() -> impl IntoView {
    let items = vec![
        Item { id: 0, name: "Fix crash on login".to_string(), tags: vec!["bug".to_string()] },
        Item { id: 1, name: "Add dark mode".to_string(), tags: vec!["feature".to_string()] },
        Item { id: 2, name: "Update API docs".to_string(), tags: vec!["docs".to_string()] },
        Item { id: 3, name: "Fix typo in header".to_string(), tags: vec!["bug".to_string(), "docs".to_string()] },
        Item { id: 4, name: "Add search".to_string(), tags: vec!["feature".to_string(), "docs".to_string()] },
    ];
    let total_count = items.len();
    let all_tags = ["bug", "feature", "docs"];

    let (active, set_active) = signal(Vec::<String>::new());

    let filtered = Memo::new(move |_| {
        let act = active.get();
        items.iter().filter(|item| {
            act.iter().all(|t| item.tags.contains(t))
        }).cloned().collect::<Vec<_>>()
    });

    view! {
        <div>
            <div class="flex gap-2">
                {all_tags.iter().map(|tag| {
                    let tag_str = tag.to_string();
                    let tag_for_memo = tag_str.clone();
                    let tag_for_click = tag_str.clone();
                    let tag_label = tag.to_string();
                    let is_active = Memo::new(move |_| active.get().contains(&tag_for_memo));
                    view! {
                        <button class=move || if is_active.get() {
                            "rounded bg-slate-900 px-3 py-1 text-white"
                        } else {
                            "rounded border border-slate-300 px-3 py-1 text-slate-700"
                        }
                        on:click=move |_| {
                            let t = tag_for_click.clone();
                            set_active.update(|prev| {
                                if prev.contains(&t) {
                                    prev.retain(|x| x != &t);
                                } else {
                                    prev.push(t.clone());
                                }
                            });
                        }>
                            {tag_label}
                        </button>
                    }
                }).collect_view()}
                <Show when=move || !active.get().is_empty()>
                    <button class="text-sm text-slate-500 underline"
                            on:click=move |_| set_active.set(Vec::new())>
                        "Clear filters"
                    </button>
                </Show>
            </div>
            <p class="mt-2 text-sm text-slate-500">
                {move || filtered.get().len()} " of " {total_count} " items"
            </p>
            <ul class="mt-2 list-disc pl-5 text-slate-700">
                <For each=move || filtered.get()
                     key=|item| item.id
                     children=move |item| view! { <li>{item.name}</li> } />
            </ul>
        </div>
    }
}
