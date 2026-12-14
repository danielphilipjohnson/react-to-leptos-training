use leptos::*;

#[component]
pub fn ChipToggle(cx: Scope) -> impl IntoView {
    let tags = vec!["react", "rust", "wasm", "signals"];
    let selected = create_signal(cx, vec!["rust".to_string()]);

    let toggle = move |t: String| {
        selected.update(|s| {
            if s.contains(&t) {
                s.retain(|x| x != &t);
            } else {
                s.push(t);
            }
        });
    };

    view! { cx,
        <div class="flex flex-wrap gap-2">
            {tags.iter().map(|t| {
                let t = t.to_string();
                let is_selected = move || selected.with(|s| s.contains(&t));
                view! { cx,
                    <button
                        key=t.clone()
                        class=move || {
                            if is_selected() {
                                "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                            } else {
                                "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                            }
                        }
                        on:click=move |_| toggle(t.clone())
                    >
                        {t}
                    </button>
                }
            }).collect::<Vec<_>>()}
        </div>
    }
}