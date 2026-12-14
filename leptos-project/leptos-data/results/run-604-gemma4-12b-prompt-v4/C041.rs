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
                    let is_selected = move || selected.get().contains(&t);
                    let class_name = move || if is_selected() {
                        "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                    } else {
                        "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                    };

                    view! {
                        <button
                            class=class_name
                            on:click=move |_| toggle(t.clone())
                        >
                            {t}
                        </button>
                    }
                }
            />
        </div>
    }
}