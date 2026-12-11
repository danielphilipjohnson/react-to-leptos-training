use::{create_signal, create_memo};

#[component]
pub fn Wizard() -> impl IntoView {
    let step = create_signal(0);
    let email = create_signal(String::new());
    let name = create_signal(String::new());

    let email_ok = create_memo(move |_| {
        let e = email.get();
        e.contains("@") && e.contains(".")
    });

    let name_ok = create_memo(move |_| {
        let n = name.get();
        n.trim().len() >= 2
    });

    view! {
        <div>
            {move || match step.get() {
                0 => view! {
                    <div>
                        <input
                            type="email"
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Email"
                            value=email
                            on:input=move |e| { email.set(e.value()) }
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=!email_ok
                            on:click=move |_| { step.set(1) }
                        >
                            "Next"
                        </button>
                    </div>
                },
                1 => view! {
                    <div>
                        <input
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Name"
                            value=name
                            on:input=move |e| { name.set(e.value()) }
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=!name_ok
                            on:click=move |_| { step.set(2) }
                        >
                            "Next"
                        </button>
                    </div>
                },
                2 => view! {
                    <div>
                        <p class="text-slate-700">
                            "Done: "
                            {name}
                            " ("
                            {email}
                            ")"
                        </p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| { step.set(0) }
                        >
                            "Restart"
                        </button>
                    </div>
                },
                _ => view! {},
            }}
        </div>
    }
}