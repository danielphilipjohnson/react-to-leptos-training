use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    view! {
        {move || if formal {
            view! {
                <h1 class="text-xl font-semibold text-slate-900">
                    {format!("Good day, {}.", name)}
                </h1>
            }
        } else {
            view! {
                <p class="text-slate-700">
                    {format!("Hey {}!", name)}
                </p>
            }
        }}
    }
}