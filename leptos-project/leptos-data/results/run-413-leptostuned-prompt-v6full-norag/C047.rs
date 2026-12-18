use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (name, set_name) = signal("");

    view! {
        <div>
            <Show when=move || step.get() == 0 fallback=move || view! { <p class="text-slate-700">{format!("Hello, {}!", name.get())}</p> }>
                <input
                    class="rounded border border-slate-300 px-3 py-1.5"
                    placeholder="Name"
                    prop:value=move || name.get()
                    on:input=move |ev| set_name.set(event_target_value(&ev))
                />
                <button
                    class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    disabled=move || name.get().is_empty()
                    on:click=move |_| set_step.update(|s| *s += 1)
                >
                    "Next"
                </button>
            </Show>
        </div>
    }
}
