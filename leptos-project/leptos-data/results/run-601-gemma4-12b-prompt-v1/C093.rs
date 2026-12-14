```rust
use leptos::*;

#[component]
pub fn Wizard() -> impl IntoView {
    let (step, set_step) = create_signal(0);
    let (email, set_email) = create_signal(String::new());
    let (name, set_name) = create_signal(String::new());

    let email_ok = move || {
        let e = email.get();
        e.contains('@') && e.contains('.')
    };

    let name_ok = move || {
        name.get().trim().len() >= 2
    };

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
                }.into_view()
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
                }.into_view()
            } else {
                view! {
                    <div>
                        <p class="text-slate-700">
                            "Done: " {name.get()} " (" {email.get()} ")"
                        </p>
                        <button
                            class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step.set(0)
                        >
                            "Restart"
                        </button>
                    </div>
                }.into_view()
            } }
        </div>
    }
}

fn event_target_value(ev: &leptos::web::html_parser::Event) -> String {
    use wasm_bindgen::JsCast;
    let target = ev.target().unwrap().unchecked_into::<web_sys::HtmlInputElement>();
    target.value()
}
```