use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let tags = vec![
        "react".to_string(),
        "rust".to_string(),
        "wasm".to_string(),
        "signals".to_string(),
    ];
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
            <For each=move || tags.clone()
                 key=|t| t.clone()
                 children=move |t| {
                     let t_class = t.clone();
                     let t_click = t.clone();
                     let t_view = t.clone();
                     let class = move || {
                         if selected.get().contains(&t_class) {
                             "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                         } else {
                             "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                         }
                     };
                     let on_click = move |_| toggle(t_click.clone());
                     view! {
                         <button class=class on:click=on_click>
                             {t_view}
                         </button>
                     }
                 } />
        </div>
    }
}