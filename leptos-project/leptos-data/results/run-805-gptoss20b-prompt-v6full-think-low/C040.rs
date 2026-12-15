use leptos::prelude::*;

#[component]
pub fn NoteSaver() -> impl IntoView {
    let (draft, set_draft) = signal(String::new());
    let (saved, set_saved) = signal(String::new());

    let draft_clone = draft.clone();
    let set_saved_clone = set_saved.clone();

    view! {
        <div>
            <textarea
                class="w-full rounded border border-slate-300 p-2"
                placeholder="Draft note"
                prop:value=move || draft.get()
                on:input=move |ev| set_draft.set(event_target_value(&ev))
            />
            <button
                class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_saved_clone.set(draft_clone.get())
            >
                "Save"
            </button>
            <Show when=move || !saved.get().is_empty() fallback=|| view! { <></> }>
                <p class="mt-2 text-slate-700">
                    "Saved: "
                    {saved}
                </p>
            </Show>
        </div>
    }
}