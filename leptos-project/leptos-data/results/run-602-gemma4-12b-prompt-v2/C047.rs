use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (name, set_name) = signal(String::new());

    let on_input = move |ev: leptos::ev::SubmitEvent| {
        let input = event_target::<leptos::html::Input>().unwrap();
        set_name(input.value());
    };

    let on_input_change = move |ev: leptos::ev::InputEvent| {
        let input = event_target::<leptos::html::Input>().unwrap();
        set_name(input.value());
    };

    view! {
        <div>
            {move || if step.get() == 0 {
                view! {
                    <div>
                        <input
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Name"
                            on:input=on_input_change
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || name.get().is_empty()
                            on:click=move |_| set_step.update(|n| *n = 1)
                        >
                            "Next"
                        </button>
                    </div>
                }.into_view()
            } else if step.get() == 1 {
                view! {
                    <div>
                        <p class="text-slate-700">"Hello, " {name} "!"</p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step.update(|n| *n = 0)
                        >
                            "Back"
                        </button>
                    </div>
                }.into_view()
            } else {
                view! { "" }.into_view()
            }}
        </div>
    }
}