use leptos::prelude::*;

#[component]
pub fn CopyEmail() -> impl IntoView {
    let (copied, set_copied) = signal(false);

    view! {
        <div class="flex items-center gap-2">
            <span class="text-slate-700">"hi@example.com"</span>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_copied.set(true)>
                {move || if copied.get() { "Copied" } else { "Copy" }}
            </button>
        </div>
    }
}
