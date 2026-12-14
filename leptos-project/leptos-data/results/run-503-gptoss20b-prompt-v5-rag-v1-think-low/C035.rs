use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    let name = name.clone();
    view! {
        {move || if formal {
            view! { <h1 class="text-xl font-semibold text-slate-900">Good day, {name}.</h1> }
        } else {
            view! { <p class="text-slate-700">Hey {name}!</p> }
        }}
    }
}