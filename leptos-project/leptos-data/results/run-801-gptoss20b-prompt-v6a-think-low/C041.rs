use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let tags = vec!["react", "rust", "wasm", "signals"];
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
                each=move || tags.clone()
                key=|t| t.to_string()
                children=move |t| {
                    let t_string = t.to_string();
                    let selected_clone = selected.clone();
                    let toggle_clone = toggle.clone();
                    view! {
                        <button
                            class=move || {
                                if selected_clone.get().contains(&t_string) {
                                    "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                                } else {
                                    "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                                }
                            }
                            on:click=move |_| toggle_clone(t_string.clone())
                        >
                            {t}
                        </button>
                    }
                }
            />
        </div>
    }
}