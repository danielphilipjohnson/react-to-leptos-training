```rust
use leptos::{provide_context, use_context, view};
use leptos::prelude::*;
use std::collections::HashMap;

#[component]
pub fn ThemedButton() -> impl IntoView {
    let (dark, set_dark) = use_context::<(ReadSignal<bool>, WriteSignal<bool>)>().expect("theme context provided");
    view! {
        <button class="rounded border border-current px-3 py-1.5" on:click=move |_| set_dark.update(|d| *d = !*d)>
            {if dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    provide_context((dark, set_dark));

    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}
```