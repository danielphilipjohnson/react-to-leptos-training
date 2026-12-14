```rust
use leptos::*;

const LINKS: &[&str] = &["Home", "About", "Contact"];

#[component]
pub fn NavBar() -> impl IntoView {
    let (active, set_active) = create_signal("Home".to_string());

    view! {
        <nav class="flex gap-4 border-b border-slate-200 pb-2">
            {LINKS.iter().map(|&l| {
                let label = l.to_string();
                let is_active = move || label == active.get();
                
                view! {
                    <button
                        class=move || if is_active() {
                            "font-semibold text-slate-900 underline".to_string()
                        } else {
                            "text-slate-500".to_string()
                        }
                        on:click=move |_| set_active.set(label.clone())
                    >
                        {label}
                    </button>
                }
            }).collect_view()}
        </nav>
    }
}
```