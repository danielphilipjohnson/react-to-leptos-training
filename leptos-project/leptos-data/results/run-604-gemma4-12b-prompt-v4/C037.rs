use leptos::prelude::*;

const LINKS = ["Home", "About", "Contact"];

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = signal("Home".to_string());

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For
                each=move || LINKS.to_vec()
                key=|l| l.clone()
                children=move |l| {
                    let l_clone = l.clone();
                    view! {
                        <button
                            class=move || if l_clone == *active.get() {
                                "font-semibold text-slate-900 underline".to_string()
                            } else {
                                "text-slate-500".to_string()
                            }
                            on:click=move |_| set_active.set(l_clone.clone())
                        >
                            {l}
                        </button>
                    }
                }
            />
        </nav>
    }
}