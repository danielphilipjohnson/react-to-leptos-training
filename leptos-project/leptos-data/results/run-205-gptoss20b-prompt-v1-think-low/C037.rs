use leptos::*;

#[component]
pub fn NavBar(cx: Scope) -> impl IntoView {
    let links = vec!["Home", "About", "Contact"];
    let (active, set_active) = create_signal(cx, "Home");

    view! { cx,
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            {links.into_iter().map(|l| {
                let l = l.to_string();
                view! { cx,
                    <button
                        key=l.clone()
                        class=move || {
                            if l == active() {
                                "font-semibold text-slate-900 underline".to_string()
                            } else {
                                "text-slate-500".to_string()
                            }
                        }
                        on:click=move |_| set_active(l.clone())
                    >
                        {l}
                    </button>
                }
            }).collect::<Vec<_>>()}
        </nav>
    }
}