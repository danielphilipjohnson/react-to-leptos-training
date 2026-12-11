use leptos::prelude::*;

const links = ["Home", "About", "Contact"];

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = signal("Home");

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For each=move || links.clone() key=|l| l children=move |l| {
                let link = l.clone();
                view! {
                    <button
                        class=move || {
                            if link == active.get() {
                                "font-semibold text-slate-900 underline"
                            } else {
                                "text-slate-500"
                            }
                        }
                        on:click=move |_| set_active.update(|a| *a = link.clone())
                    >
                        {l}
                    </button>
                }
            } />
        </nav>
    }
}