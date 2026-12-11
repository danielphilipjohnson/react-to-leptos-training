use::{
    create_signal,
    create_memo,
    show_if_some,
    view,
    dynamic!
};

#[component]
pub fn NoteSaver() -> impl IntoView {
    let (draft, set_draft) = create_signal(String::new());
    let (saved, set_saved) = create_signal(None::<String>);

    view! {
        div {
            textarea {
                class: "w-full rounded border border-slate-300 p-2",
                placeholder: "Draft note",
                value: move || draft(),
                oninput: move |e| {
                    let target = e.target();
                    set_draft.set(target.value());
                }
            }

            button {
                class: "mt-2 rounded bg-slate-900 px-3 py-1.5 text-white",
                onclick: move |_| {
                    set_saved.set(draft().clone());
                },
                children: "Save"
            }

            show_if_some(move || saved()) { |saved_value|
                p {
                    class: "mt-2 text-slate-700",
                    children: format!("Saved: {}", saved_value)
                }
            }
        }
    }
}