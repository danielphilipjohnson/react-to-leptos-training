use leptos::prelude::*;

#[component]
pub fn Wizard() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (email, set_email) = signal(String::new());
    let (name, set_name) = signal(String::new());

    let email_ok = move || email.get().includes("@") && email.get().includes(".");
    let name_ok = move || name.get().trim().len() >= 2;

    view! {
        <div>
            <Show when=move || step.get() == 0 fallback=|| {
                view! {
                    <div>
                        <input
                            type="email"
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Email"
                            prop:value=move || email.get()
                            on:input=move |ev| set_email.set(target_value(&ev))
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=!email_ok()
                            on:click=move |_| set_step.update(|s| *s += 1)
                        >
                            "Next"
                        </button>
                    </div>
                }
            }}

            <Show when=move || step.get() == 1 fallback=|| {
                view! {
                    <div>
                        <input
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Name"
                            prop:value=move || name.get()
                            on:input=move |ev| set_name.set(target_value(&ev))
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=!name_ok()
                            on:click=move |_| set_step.update(|s| *s += 1)
                        >
                            "Next"
                        </button>
                    </div>
                }
            }}

            <Show when=move || step.get() == 2 fallback=|| {
                view! {
                    <div>
                        <p class="text-slate-700">
                            "Done: {name} ({email})"
                        </p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step.set(0)
                        >
                            "Restart"
                        </button>
                    </div>
                }
            }}
        </div>
    }
}