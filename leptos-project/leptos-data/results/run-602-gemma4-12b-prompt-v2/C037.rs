use leptos::prelude::*;

const links = ["Home", "About", "Contact"];

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = signal("Home");

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            {links.into_iter().map(|l| {
                let l_clone = l.to_string();
                view! {
                    <button
                        class=move || if l_clone == active.get() {
                            "font-semibold text-slate-900 underline".to_string()
                        } else {
                            "text-slate-500".to_string()
                        }
                        on:click=move |_| set_active.set(l_clone.clone())
                    >
                        {l_clone}
                    </button>
                }
            }).collect_view()}
        </nav>
    }
}