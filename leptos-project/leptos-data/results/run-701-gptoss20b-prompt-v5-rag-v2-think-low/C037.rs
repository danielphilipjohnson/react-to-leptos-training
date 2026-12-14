use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let links = vec!["Home".to_string(), "About".to_string(), "Contact".to_string()];
    let (active, set_active) = signal(String::from("Home"));
    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For each=move || links.clone()
                 key=|l| l.clone()
                 children=move |l| {
                     let label = l.clone();
                     let for_class = l.clone();
                     let for_click = l.clone();
                     view! {
                         <button class=move || if for_class == active.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                                 on:click=move |_| set_active.set(for_click.clone())>
                             {label}
                         </button>
                     }
                 } />
        </nav>
    }
}