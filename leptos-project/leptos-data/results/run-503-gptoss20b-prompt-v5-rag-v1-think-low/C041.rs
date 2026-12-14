use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let tags = vec!["react", "rust", "wasm", "signals"]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    let (selected, set_selected) = signal(vec![String::from("rust")]);

    view! {
        <div class="flex flex-wrap gap-2">
            <For each=move || tags.clone()
                 key=|t| t.clone()
                 children=move |t| {
                     let t_clone = t.clone();
                     let selected_clone = selected.clone();
                     view! {
                         <button
                             class=move || {
                                 if selected_clone.get().contains(&t_clone) {
                                     "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
                                 } else {
                                     "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
                                 }
                             }
                             on:click=move |_| {
                                 set_selected.update(|s| {
                                     if s.contains(&t_clone) {
                                         s.retain(|x| x != &t_clone);
                                     } else {
                                         s.push(t_clone.clone());
                                     }
                                 });
                             }
                         >
                             {t_clone}
                         </button>
                     }
                 } />
        </div>
    }
}