use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = signal("Home".to_string());

    let links = vec!["Home".to_string(), "About".to_string(), "Contact".to_string()];

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For each=move || links.clone() key=|l| l.clone() children=move |l| view! {
                <button
                    class=move || if l == active.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                    on:click=move |_| set_active.set(l.clone())
                >
                    {l}
                </button>
            }/>
        </nav>
    }
}