use leptos::prelude::*;

#[component]
pub fn Wizard() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (email, set_email) = signal(String::new());
    let (name, set_name) = signal(String::new());

    let email_ok = move || email.get().contains('@') && email.get().contains('.');
    let name_ok = move || name.get().trim().len() >= 2;

    view! {
        <div>
            <Show when=move || step.get() == 0 fallback=|| view! {
                <div>
                    <input
                        type="email"
                        class="rounded border border-slate-300 px-3 py-1.5"
                        placeholder="Email"
                        prop:value=move || email.get()
                        on:input=move |ev| set_email.set(event_target_value(&ev))
                    />
                    <button
                        class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                        disabled=move || !email_ok()
                        on:click=move |_| set_step.set(1)
                    >
                        "Next"
                    </button>
                </div>
            }>
            </Show>

            <Show when=move || step.get() == 1 fallback=|| view! {
                <div>
                    <input
                        class="rounded border border-slate-300 px-3 py-1.5"
                        placeholder="Name"
                        prop:value=move || name.get()
                        on:input=move |ev| set_name.set(event_target_value(&ev))
                    />
                    <button
                        class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                        disabled=move || !name_ok()
                        on:click=move |_| set_step.set(2)
                    >
                        "Next"
                    </button>
                </div>
            }>
            </Show>

            <Show when=move || step.get() == 2 fallback=|| view! {
                <div>
                    <p class="text-slate-700">
                        "Done: "
                        {move || name.get()}
                        " ("
                        {move || email.get()}
                        ")"
                    </p>
                    <button
                        class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                        on:click=move |_| set_step.set(0)
                    >
                        "Restart"
                    </button>
                </div>
            }>
            </Show>
        </div>
    }
}