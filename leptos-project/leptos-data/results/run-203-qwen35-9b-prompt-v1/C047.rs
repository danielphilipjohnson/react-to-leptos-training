use::{
    create_signal,
    create_memo_signal,
    show_if_some,
    view,
    input,
    button,
    text,
    div,
    p,
};

#[component]
fn StepForm() -> impl IntoView {
    let (step, set_step) = create_signal(0);
    let (name, set_name) = create_signal(String::new());

    view! {
        div {
            show_if_some(|| step().map(|s| s == 0), || {
                div {
                    input {
                        class: "rounded border border-slate-300 px-3 py-1.5",
                        placeholder: "Name",
                        value: move |_| name(),
                        on_input: move |e| set_name(e.value())
                    }
                    button {
                        class: "ml-2 rounded bg-slate-900 px-3 py-1.5 text-white",
                        disabled: move |_| !name().is_empty(),
                        onclick: move |_| set_step(1),
                        children: { text("Next") }
                    }
                }
            })

            show_if_some(|| step().map(|s| s == 1), || {
                div {
                    p {
                        class: "text-slate-700",
                        children: move |_| format!("Hello, {}!", name())
                    }
                    button {
                        class: "mt-2 rounded bg-slate-200 px-3 py-1.5",
                        onclick: move |_| set_step(0),
                        children: { text("Back") }
                    }
                }
            })
        }
    }
}