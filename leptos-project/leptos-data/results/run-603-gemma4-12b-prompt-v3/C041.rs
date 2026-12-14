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
            <For
                each=move || tags.to_vec()
                key=|t| t.clone()
                children=move |t| {
                    let tag = t.clone();
                    let is_selected = move || selected.get().contains(&tag);
                    
                    view! {
                        <button
                            class=move || if is_selected() {
                                "rounded-full bg-slate-900 px-3 py-1 text-sm text-white".to_string()
                            } else {
                                "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700".to_string()
                            }
                            on:click=move |_| toggle(tag.clone())
                        >
                            {t}
                        </button>
                    }
                }
            />
        </div>
    }
}