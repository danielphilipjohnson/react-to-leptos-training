use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let links = vec!["Home", "About", "Contact"];
    let (active, set_active) = signal(String::from("Home"));

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For each=move || links
                 key=|l| l.to_string()
                 children=move |l| view! {
                     <button
                         class=move || if l == active.get() {
                             "font-semibold text-slate-900 underline"
                         } else {
                             "text-slate-500"
                         }
                         on:click=move |_| set_active.set(l.to_string())
                     >
                         {l}
                     </button>
                 } />
        </nav>
    }
}