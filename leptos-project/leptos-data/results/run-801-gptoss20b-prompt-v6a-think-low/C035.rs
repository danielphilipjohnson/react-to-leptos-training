use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    let name = name.clone();
    let formal = formal;
    view! {
        <Show
            when=move || formal
            fallback=|| view! { <p class="text-slate-700">{move || format!("Hey {}!", name)}</p> }
        >
            <h1 class="text-xl font-semibold text-slate-900">{move || format!("Good day, {}.", name)}</h1>
        </Show>
    }
}