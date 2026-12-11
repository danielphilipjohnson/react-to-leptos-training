use :: { create_signal, create_memo, move_fn };
use leptos::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let tags = vec!["react".to_string(), "rust".to_string(), "wasm".to_string(), "signals".to_string()];
    let selected = create_signal::<Vec<String>>(vec!["rust".to_string()]);

    let toggle = move_fn(|t: String| {
        let mut s = selected.update();
        if s.contains(&t) {
            s.retain(|x| x != &t);
        } else {
            s.push(t);
        }
    });

    view! {
        <div class="flex flex-wrap gap-2">
            {tags.iter().map(move |t| {
                let t = (*t).clone();
                let is_selected = move_fn(|_| selected.get().contains(&t));
                view! {
                    <button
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
            })}
        </div>
    }
}