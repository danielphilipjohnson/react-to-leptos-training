```rust
use leptos::*;

#[component]
fn IncrementButton(on_click: impl Fn() + 'static) -> View {
    view! {
        <button
            class="rounded bg-slate-900 px-3 py-1.5 text-white"
            on:click=move |_| on_click()
        >
            "Increment"
        </button>
    }
}

#[component]
pub fn Parent() -> View {
    let (count, set_count) = create_signal(0);

    let on_increment = move |_| {
        set_count.update(|n| *n += 1);
    };

    view! {
        <div>
            <p class="text-slate-700">"Count: " {count}</p>
            <IncrementButton on_click=on_increment />
        </div>
    }
}
```