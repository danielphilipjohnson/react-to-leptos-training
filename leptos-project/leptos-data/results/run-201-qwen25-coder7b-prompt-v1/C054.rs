```rust
use leptos::*;

#[component]
fn EffectDeps(cx: Scope) -> Element {
    let (count, set_count) = create_signal(cx, 1);
    let (last_doubled, set_last_doubled) = create_signal(cx, 2);

    create_effect(cx, move |_| {
        set_last_doubled.set(count.get() * 2);
    });

    view! { cx,
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_count.update(|c| *c += 1)
            >
                "Count: {count.get()}"
            </button>
            <p class="mt-2 text-slate-700">"Last doubled: {last_doubled.get()}"</p>
        </div>
    }
}
```