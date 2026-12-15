use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let tags = vec!["react", "rust", "wasm", "signals"];
    let (selected, set_selected) = signal(vec!["rust".to_string()]);

    let toggle = move |t: String| {
        let t_clone = t.clone();
        set_selected.update(|s| {
            if s.contains(&t_clone) {
                s.retain(|x| x != &t_clone);
            } else {
                s.push(t_clone);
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
                    let is_selected = selected.get().contains(&t_clone);
                    let class_name = if is_selected {
                        "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                    } else {
                        "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                    };
                    view! {
                        <button
                            class=class_name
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