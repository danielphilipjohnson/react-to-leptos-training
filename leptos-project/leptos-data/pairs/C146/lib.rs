use leptos::prelude::*;

#[component]
fn Greeting(#[prop(default = "World".to_string())] name: String) -> impl IntoView {
    view! {
        <p class="text-slate-700">"Hello, " {name} "!"</p>
    }
}

#[component]
pub fn DefaultProp() -> impl IntoView {
    view! {
        <div>
            <Greeting />
            <Greeting name="Leptos".to_string() />
        </div>
    }
}
