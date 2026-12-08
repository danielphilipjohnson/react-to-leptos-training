use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust".to_string()]);
    let tags = vec!["react", "rust", "wasm", "signals"];

    view! {
        <div class="flex flex-wrap gap-2">
            <For each=move || tags.clone()
                 key=|t| *t
                 children=move |t| {
                     let t_owned = t.to_string();
                     let t_toggle = t.to_string();
                     view! {
                         <button class=move || if selected.get().contains(&t_owned) { "rounded-full bg-slate-900 px-3 py-1 text-sm text-white" } else { "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700" }
                                 on:click=move |_| set_selected.update(|s| {
                                     if s.contains(&t_toggle) { s.retain(|x| *x != t_toggle); } else { s.push(t_toggle.clone()); }
                                 })>
                             {t}
                         </button>
                     }
                 } />
        </div>
    }
}
