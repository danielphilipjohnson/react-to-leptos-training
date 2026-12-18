use leptos::prelude::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
    let name_clone = name.clone();
    view! {
        <Show when=move || formal
              fallback=move || {
                  let text_fb = name_clone.clone();
                  view! { <p class="text-slate-700">"Hey " {text_fb} "!"</p> }
              } >
            <h1 class="text-xl font-semibold text-slate-900">"Good day, " {name_clone} "."</h1>
        </Show>
    }
}
