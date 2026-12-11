use leptos::prelude::*;

const tags: [&str; 4] = ["react", "rust", "wasm", "signals"];

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust".to_string()]);

    let toggle = move |t: String| {
        let mut current = selected.get_untracked();
        if current.contains(&t.clone()) {
            set_selected(move || current.iter().filter(|x| x != &t).cloned().collect());
        } else {
            set_selected(move || {
                let mut new_vec = current.clone();
                new_vec.push(t);
                new_vec
            });
        }
    };

    view! {
        <div class="flex flex-wrap gap-2">
            {tags.iter().map(|t| {
                let t_str = (*t).to_string();
                let is_selected = selected.get_untracked().contains(&t_str);

                view! {
                    <button
                        key={t}
                        class=match is_selected {
                            true => "rounded-full bg-slate-900 px-3 py-1 text-sm text-white",
                            false => "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                        }
                        on:click=move |_| toggle(t_str.clone())
                    >
                        {t}
                    </button>
                }
            })}
        </div>
    }
}