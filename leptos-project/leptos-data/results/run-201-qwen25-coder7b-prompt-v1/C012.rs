```rust
use leptos::*;

#[component]
fn DoubleCount(cx: Scope) -> Element {
    let (count, set_count) = create_signal(cx, 3);
    let double = move || count.get() * 2;

    view! {
        cx,
        <div>
            <p class="text-slate-700">
                {move || format!("{} x 2 = {}", count.get(), double())}
            </p>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_count.update(|c| *c += 1)
            >
                "+1"
            </button>
        </div>
    }
}
```