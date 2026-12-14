use leptos::prelude::*;

const LINKS = ["Home", "About", "Contact"];

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = signal("Home");

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For
                each=move || LINKS.to_vec()
                key=|l| l.to_string()
                children=move |l| {
                    let l_str = l.to_string();
                    let is_active = move || l_str == active.get();
                    view! {
                        <button
                            class=move || if is_active() {
                                "font-semibold text-slate-900 underline".to_string()
                            } else {
                                "text-slate-500".to_string()
                            }
                            on:click=move |_| set_active.set(l_str.clone())
                        >
                            {l_str}
                        </button>
                    }
                }
            />
        </nav>
    }
}