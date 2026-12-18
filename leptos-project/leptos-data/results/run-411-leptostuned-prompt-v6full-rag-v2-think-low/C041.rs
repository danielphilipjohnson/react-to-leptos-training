use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust".to_string()]);
    let tags = vec!["react".to_string(), "rust".to_string(), "wasm".to_string(), "signals".to_string()];
    
    view! {
        <div class="flex flex-wrap gap-2">
            {For::new(move || tags.clone())
                .key(|t| t.clone())
                .children(move |t| {
                    let tag = t.clone();
                    let is_selected = selected.get().contains(&tag);
                    view! {
                        <button class=move || if is_selected { "rounded-full bg-slate-900 px-3 py-1 text-sm text-white" } else { "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700" }
                                on:click=move |_| set_selected.update(|s| {
                                    if s.contains(&tag) {
                                        s.retain(|x| x != &tag);
                                    } else {
                                        s.push(tag.clone());
                                    }
                                })>
                            {t}
                        </button>
                    }
                })
                .fallback(move || view! {})}
        </div>
    }
}