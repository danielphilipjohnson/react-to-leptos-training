use leptos::*;
use leptos::ev::InputEvent;

#[component]
pub fn Wizard(cx: Scope) -> impl IntoView {
    let (step, set_step) = create_signal(cx, 0);
    let (email, set_email) = create_signal(cx, String::new());
    let (name, set_name) = create_signal(cx, String::new());

    let email_ok = move || email().contains("@") && email().contains(".");
    let name_ok = move || name().trim().len() >= 2;

    view! { cx,
        <div>
            {move || match step() {
                0 => view! { cx,
                    <div>
                        <input
                            type="email"
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Email"
                            value={email()}
                            on:input=move |ev: InputEvent| {
                                let input: HtmlInputElement = ev.target_unchecked_into();
                                set_email(input.value());
                            }
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled={!email_ok()}
                            on:click=move |_| set_step(1)
                        >
                            "Next"
                        </button>
                    </div>
                },
                1 => view! { cx,
                    <div>
                        <input
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Name"
                            value={name()}
                            on:input=move |ev: InputEvent| {
                                let input: HtmlInputElement = ev.target_unchecked_into();
                                set_name(input.value());
                            }
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled={!name_ok()}
                            on:click=move |_| set_step(2)
                        >
                            "Next"
                        </button>
                    </div>
                },
                2 => view! { cx,
                    <div>
                        <p class="text-slate-700">
                            {format!("Done: {} ({})", name(), email())}
                        </p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step(0)
                        >
                            "Restart"
                        </button>
                    </div>
                },
                _ => view! { cx, <></> },
            }}
        </div>
    }
}