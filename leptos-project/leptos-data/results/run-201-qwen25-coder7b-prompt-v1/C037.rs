```rust
use leptos::*;

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = create_signal("Home");

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            {links.iter().map(|l| {
                view! {
                    <button
                        key=l
                        class=if *active.get() == *l { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
                        on:click=move |_| set_active.set(l.clone())
                    >
                        {l}
                    </button>
                }
            }).collect::<Vec<_>>()}
        </nav>
    }
}

static links: Vec<&str> = vec!["Home", "About", "Contact"];
```