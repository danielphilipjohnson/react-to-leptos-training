```rust
use leptos::*;

#[component]
pub fn TitleGreeting(#[prop(into)] name: String, #[prop(into)] formal: bool) -> impl IntoView {
    view! {
        {
            if formal {
                view! {
                    <h1 class="text-xl font-semibold text-slate-900">
                        {format!("Good day, {}.", name)}
                    </h1>
                }.into_view()
            } else {
                view! {
                    <p class="text-slate-700">
                        {format!("Hey {}!", name)}
                    </p>
                }.into_view()
            }
        }
    }
}
```