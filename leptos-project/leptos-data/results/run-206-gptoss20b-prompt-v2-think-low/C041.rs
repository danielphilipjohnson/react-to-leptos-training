use leptos::prelude::*;

const TAGS: &[&str] = &["react", "rust", "wasm", "signals"];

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
            {TAGS.iter().map(|&t| {
                let t_string = t.to_string();
                let is_selected = selected.with(|s| s.contains(&t_string));
                let class = if is_selected {
                    "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                } else {
                    "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                };
                view! {
                    <button
                        key={t}
                        class=class
                        on:click=move |_| toggle(t_string.clone())
                    >
                        {t}
                    </button>
                }
            }).collect::<Vec<_>>()}
        </div>
    }
}