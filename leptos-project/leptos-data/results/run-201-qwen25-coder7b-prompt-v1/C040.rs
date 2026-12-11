```rust
use leptos::*;

#[component]
fn NoteSaver(cx: Scope) -> Element {
    let (draft, set_draft) = create_signal(cx, String::new());
    let (saved, set_saved) = create_signal(cx, String::new());

    view! { cx,
        <div>
            <textarea
                class="w-full rounded border border-slate-300 p-2"
                placeholder="Draft note"
                value=move || draft.get()
                on:input=move |ev| {
                    set_draft.set(event_target_value(&ev))
                }
            />
            <button
                class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    set_saved.set(draft.get())
                }
            >
                "Save"
            </button>
            {move || if !saved.get().is_empty() {
                view! { cx,
                    <p class="mt-2 text-slate-700">"Saved: " {saved.get()}</p>
                }
            } else {
                Element::empty()
            }}
        </div>
    }
}
```