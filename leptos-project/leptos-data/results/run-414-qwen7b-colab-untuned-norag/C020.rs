```rust
use leptos::prelude::*;

#[component]
pub fn Card(title: String, body: String) -> impl IntoView {
    view! {
        <div class="rounded border border-slate-200 p-4 shadow-sm">
            <h2 class="text-lg font-semibold text-slate-900">{title}</h2>
            <p class="mt-1 text-slate-600">{body}</p>
        </div>
    }
}
```