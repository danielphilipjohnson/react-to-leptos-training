use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust".to_string()]);
    let tags = vec!["react", "rust", "wasm", "signals"];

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
                each=move || tags.clone()
                key=|t| t.clone()
                children=move |t| {
                    let t_clone = t.clone();
                    view! {
                        <button
                            class=move || {
                                if selected.get().contains(&t_clone) {
                                    "rounded-full bg-slate-900 px-3 py-1 text-sm text-white".to_string()
                                } else {
                                    "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700".to_string()
                                }
                            }
                            on:click=move |_| toggle(t_clone.clone())
                        >
                            {t}
                        </button>
                    }
                }
            />
        </div>
    }
}