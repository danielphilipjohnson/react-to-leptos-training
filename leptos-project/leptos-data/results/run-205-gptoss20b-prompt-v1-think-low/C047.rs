use leptos::*;

#[component]
pub fn StepForm(cx: Scope) -> impl IntoView {
    let (step, set_step) = create_signal(cx, 0);
    let (name, set_name) = create_signal(cx, String::new());

    view! { cx,
        <div>
            {move || match step() {
                0 => view! { cx,
                    <div>
                        <input
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Name"
                            value=name()
                            on:input=move |ev| {
                                let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                                set_name(input.value());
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
                },
                1 => view! { cx,
                    <div>
                        <p class="text-slate-700">"Hello, " {name()} "!"</p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step(0)
                        >
                            "Back"
                        </button>
                    </div>
                },
                _ => view! { cx, <></> },
            }}
        </div>
    }
}