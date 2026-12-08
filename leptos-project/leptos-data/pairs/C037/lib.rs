use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = signal("Home".to_string());
    let links = vec!["Home", "About", "Contact"];

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For each=move || links.clone()
                 key=|l| *l
                 children=move |l| {
                     let l_owned = l.to_string();
                     let l_label = l.to_string();
                     view! {
                         <button class=move || if active.get() == l_owned { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                 on:click=move |_| set_active.set(l_label.clone())>
                             {l}
                         </button>
                     }
                 } />
        </nav>
    }
}
