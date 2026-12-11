```rust
use leptos::*;

#[component]
fn StepForm(cx: Scope) -> Element {
    let (step, set_step) = create_signal(cx, 0);
    let (name, set_name) = create_signal(cx, String::new());

    view! { cx,
        <div>
            {if step.get() == 0 {
                view! { cx,
                    <div>
                        <input
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Name"
                            value=move || name.get()
                            on:input=move |ev| {
                                set_name.set(ev.target.value().unwrap_or_default());
                            }
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || name.get().is_empty()
                            on:click=move |_| set_step.set(1)
                        >
                            Next
                        </button>
                    </div>
                }
            } else if step.get() == 1 {
                view! { cx,
                    <div>
                        <p class="text-slate-700">Hello, {name.get()}!</p>
                        <button class="mt-2 rounded bg-slate-200 px-3 py-1.5" on:click=move |_| set_step.set(0)>
                            Back
                        </button>
                    </div>
                }
            }}
        </div>
    }
}
```