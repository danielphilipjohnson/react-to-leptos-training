use leptos::prelude::*;

#[component]
pub fn NoteSaver() -> impl IntoView {
    let (draft, set_draft) = signal(String::new());
    let (saved, set_saved) = signal(String::new());

    let on_input = move |ev: leptos::ev::SubmitEvent| {
        let target = event_target::<leptos::html::HtmlTextAreaElement>(&ev).unwrap();
        set_draft.set(target.value());
    };

    let on_click = move |_| {
        set_saved.set(draft.get());
    };

    view! {
        <div>
            <textarea
                class="w-full rounded border border-slate-300 p-2"
                placeholder="Draft note"
                prop:value=draft
                on:input=on_input
            />
            <button
                class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=on_click
            >
                "Save"
            </button>
            {move || if !saved.get().is_empty() {
                view! { <p class="mt-2 text-slate-700">"Saved: " {saved.get()}</p> }
            } else {
                view! { <p></p> }
            }}
        </div>
    }
}