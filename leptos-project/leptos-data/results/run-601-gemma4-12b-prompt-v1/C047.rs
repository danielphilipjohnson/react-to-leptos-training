```rust
use leptos::*;

#[component]
pub fn StepForm() -> impl IntoView {
    let (step, set_step) = create_signal(0);
    let (name, set_name) = create_signal(String::new());

    let on_input = move |ev: leptos::ev::SubmitEvent| {
        let input = event_target::<html::HTMLInputElement>().unwrap();
        set_name.set(input.value());
    };

    let on_input_change = move |ev: leptos::ev::InputEvent| {
        let input = event_target::<html::HTMLInputElement>().unwrap();
        set_name.set(input.value());
    };

    view! {
        <div>
            {move || if step.get() == 0 {
                view! {
                    <div>
                        <input
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Name"
                            r#type="text"
                            on:input=on_input_change
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || name.get().is_empty()
                            on:click=move |_| set_step.set(1)
                        >
                            "Next"
                        </button>
                    </div>
                }.into_view()
            } else {
                view! {
                    <div>
                        <p class="text-slate-700">"Hello, " {name} "!"</p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step.set(0)
                        >
                            "Back"
                        </button>
                    </div>
                }.into_view()
            }}
        </div>
    }
}
```