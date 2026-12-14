use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let links = vec!["Home", "About", "Contact"];
    let (active, set_active) = signal("Home".to_string());

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            {links.iter().map(|l| {
                let l = l.to_string();
                let active_clone = active.clone();
                let set_active_clone = set_active.clone();
                view! {
                    <button
                        key=l.clone()
                        class=move || {
                            if active_clone() == l {
                                "font-semibold text-slate-900 underline".to_string()
                            } else {
                                "text-slate-500".to_string()
                            }
                        }
                        on:click=move |_| set_active_clone(l.clone())
                    >
                        {l}
                    </button>
                }
            }).collect::<Vec<_>>()}
        </nav>
    }
}