```rust
use leptos::*;

#[component]
pub fn ProfileForm(cx: Scope) -> Element {
    let (first, set_first) = create_signal(cx, String::new());
    let (last, set_last) = create_signal(cx, String::new());

    let full_name = move || {
        vec![first.get(), last.get()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };

    view! { cx,
        <form class="flex flex-col gap-2" on:submit=|e| e.prevent_default() {
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="First name"
                value=first.get()
                on:input=move |e| set_first.set(e.target.value())
            />
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Last name"
                value=last.get()
                on:input=move |e| set_last.set(e.target.value())
            />
            <p class="text-slate-700">Full name: {full_name() or "—"}</p>
        }}
    }
}
```