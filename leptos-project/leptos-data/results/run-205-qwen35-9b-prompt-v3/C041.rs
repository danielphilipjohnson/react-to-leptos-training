use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust".to_string()]);

    let toggle = move |t: String| {
        move |_| {
            let t_clone = t.clone();
            set_selected.update(|s| {
                if s.contains(&t_clone) {
                    s.retain(|x| x != &t_clone);
                } else {
                    s.push(t_clone.clone());
                }
                s.clone()
            });
        }
    };

    view! {
        <div class="flex flex-wrap gap-2">
            <For each=move || tags.get() key=|t| t children=move |t| {
                let is_selected = move || selected().contains(t);
                view! {
                    <button
                        key={t}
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
            }}
        </div>
    }
}