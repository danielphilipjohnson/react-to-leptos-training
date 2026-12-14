use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let tags = vec!["react", "rust", "wasm", "signals"];
    let (selected, set_selected) = signal(vec!["rust".to_string()]);

    view! {
        <div class="flex flex-wrap gap-2">
            <For
                each=move || tags.iter().cloned().collect::<Vec<_>>()
                key=|t| t.clone()
                children=move |t| {
                    let t_clone = t.clone();
                    view! {
                        <button
                            class=move || {
                                if selected.get().contains(&t_clone) {
                                    "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                                } else {
                                    "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                                }
                            }
                            on:click=move |_| {
                                let t_inner = t_clone.clone();
                                set_selected.update(|s| {
                                    if s.contains(&t_inner) {
                                        s.retain(|x| x != &t_inner);
                                    } else {
                                        s.push(t_inner.clone());
                                    }
                                });
                            }
                        >
                            {t_clone}
                        </button>
                    }
                }
            />
        </div>
    }
}