use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    let name_main = name.clone();
    let name_fallback = name;

    view! {
        <Show when=move || formal
              fallback=move || view! { <p class="text-slate-700">"Hey " {name_fallback.clone()} "!"</p> }>
            <h1 class="text-xl font-semibold text-slate-900">"Good day, " {name_main.clone()} "."</h1>
        </Show>
    }
}
