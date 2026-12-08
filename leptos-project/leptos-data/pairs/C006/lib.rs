use leptos::prelude::*;

#[component]
pub fn Greeting(name: String) -> impl IntoView {
    view! {
        <h1 class="text-xl font-semibold text-slate-900">"Hello, " {name} "!"</h1>
    }
}
