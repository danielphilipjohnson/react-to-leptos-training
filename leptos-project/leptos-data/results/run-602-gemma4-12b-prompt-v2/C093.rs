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
                view! {
                    <div>
                        <input
                            type="email"
                            class="rounded border border-slate-300 px-3 py-1.5"
                            placeholder="Email"
                            on:input=move |ev| {
                                set_email.set(event_target_value(&ev));
                            }
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || !email_ok()
                            on:click=move |_| set_step.set(1)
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
                            on:input=move |ev| {
                                set_name.set(event_target_value(&ev));
                            }
                        />
                        <button
                            class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || !name_ok()
                            on:click=move |_| set_step.set(2)
                        >
                            "Next"
                        </button>
                    </div>
                }
            } else {
                view! {
                    <div>
                        <p class="text-slate-700">"Done: " {move || name.get()} {move || format!(" ({})", email.get())}</p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step.set(0)
                        >
                            "Restart"
                        </button>
                    </div>
                }
            } }
        </div>
    }
}

fn event_target_value(ev: leptos::web::Event) -> String {
    use wasm_bindgen::JsCast;
    let target = event_target(&ev);
    let input = target.unchecked_into::<web_sys::HtmlInputElement>();
    input.value()
}