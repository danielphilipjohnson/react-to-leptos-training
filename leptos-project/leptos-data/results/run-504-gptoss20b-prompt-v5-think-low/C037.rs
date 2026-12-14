use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let links = vec!["Home".to_string(), "About".to_string(), "Contact".to_string()];
    let (active, set_active) = signal("Home".to_string());

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For
                each=move || links.clone()
                key=|l| l.clone()
                children=move |l| {
                    let l_clone = l.clone();
                    let l_click = l_clone.clone();
                    view! {
                        <button
                            class=move || if l_clone == active.get() {
                                "font-semibold text-slate-900 underline"
                            } else {
                                "text-slate-500"
                            }
                            on:click=move |_| set_active.set(l_click.clone())
                        >
                            {l_clone}
                        </button>
                    }
                }
            />
        </nav>
    }
}