use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    view! {
        <Show when=move || formal.get() fallback=move || view! { <p class="text-slate-700">"Hey " {name.clone()} "!"</p> }>
            <h1 class="text-xl font-semibold text-slate-900">"Good day, " {name} "."</h1>
        </Show>
    }
}
