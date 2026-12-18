```rust
use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = signal("Home");
    let links = vec!["Home", "About", "Contact"];

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            <For each=move || links.clone() key=|l| *l children=move |l| {
                view! {
                    <button
                        class=move || if active.get() == l { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                        on:click=move |_| set_active.set(l)
                    >{l}</button>
                }
            }/>
        </nav>
    }
}
```