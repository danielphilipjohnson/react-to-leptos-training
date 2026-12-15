use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    let name_clone = name.clone();
    let formal_clone = formal;
    view! {
        <Show when=move || formal_clone
            fallback=move || view! { <p class="text-slate-700">Hey {name_clone.clone()}!</p> }>
            <h1 class="text-xl font-semibold text-slate-900">Good day, {name_clone}.</h1>
        </Show>
    }
}