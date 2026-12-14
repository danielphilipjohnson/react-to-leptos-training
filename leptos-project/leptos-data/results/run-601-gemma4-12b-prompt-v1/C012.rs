```rust
use leptos::*;

#[component]
pub fn DoubleCount() -> impl IntoView {
    let (count, set_count) = create_signal(3);
    let double = move || count.get() * 2;

    view! {
        <div>
            <p class="text-slate-700">
                {move || count.get()} "x 2 = " {move || double()}
            </p>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    set_count.update(|n| *n += 1);
                }
            >
                "+1"
            </button>
        </div>
    }
}
```