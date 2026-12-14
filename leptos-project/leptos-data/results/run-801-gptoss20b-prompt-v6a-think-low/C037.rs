use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let links = vec!["Home", "About", "Contact"];
    let (active, set_active) = signal("Home".to_string());

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For
                each=move || links.clone()
                key=|l| l
                children=move |l| {
                    let l = l.clone();
                    view! {
                        <button
                            class=move || if active.get() == l {
                                "font-semibold text-slate-900 underline"
                            } else {
                                "text-slate-500"
                            }
                            on:click=move |_| set_active.set(l.to_string())
                        >
                            {l}
                        </button>
                    }
                }
            />
        </nav>
    }
}