use leptos::prelude::*;

#[component]
pub fn FruitList() -> impl IntoView {
    let fruits = vec!["Apple", "Banana", "Cherry"];

    view! {
        <ul class="list-disc pl-5 text-slate-700">
            <For each=move || fruits.clone()
                 key=|f| *f
                 children=move |f| view! { <li>{f}</li> } />
        </ul>
    }
}
