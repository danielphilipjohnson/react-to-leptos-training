use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    let name_h1 = name.clone();
    let name_p = name.clone();
    view! {
        <Show when=move || formal
              fallback=move || view! { <p class="text-slate-700">{format!("Hey {}!", name_p)}</p> }>
            <h1 class="text-xl font-semibold text-slate-900">{format!("Good day, {}.", name_h1)}</h1>
        </Show>
    }
}