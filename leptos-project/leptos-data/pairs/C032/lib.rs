use leptos::prelude::*;

#[component]
pub fn CopyButton() -> impl IntoView {
    let (copied, set_copied) = signal(false);

    view! {
        <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_copied.set(true)>
            {move || if copied.get() { "Copied!" } else { "Copy" }}
        </button>
    }
}
