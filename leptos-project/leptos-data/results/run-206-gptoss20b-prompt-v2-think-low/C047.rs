use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (name, set_name) = signal(String::new());

    view! {
        <div>
            {move || {
                if step() == 0 {
                    view! {
                        <div>
                            <input
                                class="rounded border border-slate-300 px-3 py-1.5"
                                placeholder="Name"
                                value=name()
                                on:input=move |ev: leptos::ev::Event| {
                                    let val = event_target_value(&ev);
                                    set_name(val);
                                }
                            />
                            <button
                                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                disabled=!name().is_empty()
                                on:click=move |_| set_step(1)
                            >
                                "Next"
                            </button>
                        </div>
                    }
                } else if step() == 1 {
                    view! {
                        <div>
                            <p class="text-slate-700">format!("Hello, {}!", name())</p>
                            <button
                                class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                                on:click=move |_| set_step(0)
                            >
                                "Back"
                            </button>
                        </div>
                    }
                } else {
                    view! {}
                }
            }}
        </div>
    }
}