use leptos::prelude::*;

#[component]
pub fn Wizard() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (email, set_email) = signal(String::new());
    let (name, set_name) = signal(String::new());

    let email_ok = move || email.get().contains("@") && email.get().contains(".");
    let name_ok = move || name.get().trim().len() >= 2;

    view! {
        <div>
            {move || {
                if step.get() == 0 {
                    view! {
                        <div>
                            <input
                                type="email"
                                class="rounded border border-slate-300 px-3 py-1.5"
                                placeholder="Email"
                                value=move || email.get()
                                on:input=move |ev| {
                                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                                    set_email(input.value());
                                }
                            />
                            <button
                                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                disabled=!email_ok()
                                on:click=move |_| set_step(1)
                            >
                                "Next"
                            </button>
                        </div>
                    }
                } else if step.get() == 1 {
                    view! {
                        <div>
                            <input
                                class="rounded border border-slate-300 px-3 py-1.5"
                                placeholder="Name"
                                value=move || name.get()
                                on:input=move |ev| {
                                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                                    set_name(input.value());
                                }
                            />
                            <button
                                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                disabled=!name_ok()
                                on:click=move |_| set_step(2)
                            >
                                "Next"
                            </button>
                        </div>
                    }
                } else {
                    view! {
                        <div>
                            <p class="text-slate-700">
                                {format!("Done: {} ({})", name.get(), email.get())}
                            </p>
                            <button
                                class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                                on:click=move |_| set_step(0)
                            >
                                "Restart"
                            </button>
                        </div>
                    }
                }
            }}
        </div>
    }
}