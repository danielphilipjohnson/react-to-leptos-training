```rust
use leptos::*;

#[component]
pub fn NoteSaver() -> impl IntoView {
    let (draft, set_draft) = create_signal(String::new());
    let (saved, set_saved) = create_signal(String::new());

    let on_save = move |_| {
        set_saved.set(draft.get());
    };

    view! {
        <div>
            <textarea
                class="w-full rounded border border-slate-300 p-2"
                placeholder="Draft note"
                prop:value=draft
                on:input=move |ev| {
                    set_draft.set(event_target_value(&ev));
                }
            />
            <button
                class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=on_save
            >
                "Save"
            </button>
            {move || {
                if !saved.get().is_empty() {
                    view! { <p class="mt-2 text-slate-700">"Saved: " {saved.get()}</p> }.into_view()
                } else {
                    view! {}.into_view()
                }
            }}
        </div>
    }
}
```