use leptos::*;

#[component]
pub fn NoteSaver(cx: Scope) -> impl IntoView {
    let (draft, set_draft) = create_signal(cx, String::new());
    let (saved, set_saved) = create_signal(cx, String::new());

    view! { cx,
        <div>
            <textarea
                class="w-full rounded border border-slate-300 p-2"
                placeholder="Draft note"
                bind:value=draft
                on:input=move |ev| {
                    let value = event_target_value(&ev);
                    set_draft(value);
                }
            />
            <button
                class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    set_saved(draft.get());
                }
            >
                "Save"
            </button>
            {move || if !saved.get().is_empty() {
                view! { cx,
                    <p class="mt-2 text-slate-700">
                        "Saved: " {saved.get()}
                    </p>
                }
            } else {
                view! { cx, <></> }
            }}
        </div>
    }
}