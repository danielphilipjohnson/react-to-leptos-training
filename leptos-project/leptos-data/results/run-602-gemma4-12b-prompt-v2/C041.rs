use leptos::prelude::*;

const tags = ["react", "rust", "wasm", "signals"];

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust".to_string()]);

    let toggle = move |t: String| {
        set_selected.update(|s| {
            if s.contains(&t) {
                s.retain(|x| x != &t);
            } else {
                s.push(t);
            }
        });
    };

    view! {
        <div class="flex flex-wrap gap-2">
            {tags.into_iter().map(|t| {
                let tag = t.to_string();
                view! {
                    <button
                        class=move || {
                            if selected.get().contains(&tag) {
                                "rounded-full bg-slate-900 px-3 py-1 text-sm text-white".to_string()
                            } else {
                                "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700".to_string()
                            }
                        }
                        on:click=move |_| toggle(tag.clone())
                    >
                        {tag}
                    </button>
                }
            }).collect_view()}
        </div>
    }
}