use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (name, set_name) = signal(String::new());

    let name_input = name.clone();
    let set_name_input = set_name.clone();
    let step_next = set_step.clone();
    let step_back = set_step.clone();

    view! {
        <div>
            <Show when=move || step.get() == 0>
                <div>
                    <input
                        class="rounded border border-slate-300 px-3 py-1.5"
                        placeholder="Name"
                        value=move || name_input.get()
                        on:input=move |ev| set_name_input.set(event_target_value(&ev))
                    />
                    <button
                        class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                        disabled=move || name_input.get().is_empty()
                        on:click=move |_| step_next.set(1)
                    >
                        Next
                    </button>
                </div>
            </Show>
            <Show when=move || step.get() == 1>
                <div>
                    <p class="text-slate-700">
                        Hello, {move || name.get()}!
                    </p>
                    <button
                        class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                        on:click=move |_| step_back.set(0)
                    >
                        Back
                    </button>
                </div>
            </Show>
        </div>
    }
}