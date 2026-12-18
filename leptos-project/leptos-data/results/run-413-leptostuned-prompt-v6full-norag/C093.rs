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
            {move || if step.get() == 0 {
                let e_email = email.get();
                let e_name = name.get();
                view! {
                    <input type="email"
                           class="rounded border border-slate-300 px-3 py-1.5"
                           placeholder="Email"
                           prop:value=move || e_email.clone()
                           on:input=move |ev| set_email.set(event_target_value(&ev)) />
                    <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || !email_ok()>
                        "Next"
                    </button>
                }
            } else if step.get() == 1 {
                let e_email = email.get();
                let e_name = name.get();
                view! {
                    <input class="rounded border border-slate-300 px-3 py-1.5"
                           placeholder="Name"
                           prop:value=move || e_name.clone()
                           on:input=move |ev| set_name.set(event_target_value(&ev)) />
                    <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || !name_ok()>
                        "Next"
                    </button>
                }
            } else {
                let e_email = email.get();
                let e_name = name.get();
                view! {
                    <p class="text-slate-700">"Done: " {e_name} " (" {e_email})"</p>
                    <button class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step.set(0)>
                        "Restart"
                    </button>
                }
            }}
        </div>
    }
}
