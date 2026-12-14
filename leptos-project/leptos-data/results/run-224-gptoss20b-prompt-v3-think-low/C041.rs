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
                s.push(t.clone());
            }
        });
    };

    view! {
        <div class="flex flex-wrap gap-2">
            <For
                each=move || tags.clone()
                key=|t| t.to_string()
                children=move |t| {
                    let t_str = t.to_string();
                    let t_clone = t_str.clone();
                    view! {
                        <button
                            class=move || if selected.get().contains(&t_str) {
                                "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                            } else {
                                "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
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