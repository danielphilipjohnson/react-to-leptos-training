```rust
use leptos::*;

#[component]
pub fn EffectDeps() -> impl IntoView {
    let (count, set_count) = create_signal(1);
    let (last_doubled, set_last_doubled) = create_signal(2);

    create_effect(move |_| {
        let current_count = count.get();
        set_last_doubled.set(current_count * 2);
    });

    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    set_count.update(|n| *n += 1);
                }
            >
                {move || format!("Count: {}", count.get())}
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("Last doubled: {}", last_doubled.get())}
            </p>
        </div>
    }
}
```