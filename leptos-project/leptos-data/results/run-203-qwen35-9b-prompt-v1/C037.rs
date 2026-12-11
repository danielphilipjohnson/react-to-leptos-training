use::{signal::Signal, create_signal, move_effect};
use leptos::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let links = ["Home", "About", "Contact"];
    let active = create_signal(String::from("Home"));

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            {links.iter().map(|l| {
                move || {
                    let l = *l;
                    let active = active.get();
                    let is_active = &active == l;

                    view! {
                        <button
                            class={if is_active { "font-semibold text-slate-900 underline" } else { "text-slate-500" }}.as_str()}
                            on:click=move |_| active.set(l.clone())
                        >
                            {l}
                        </button>
                    }
                }
            })}
        </nav>
    }
}