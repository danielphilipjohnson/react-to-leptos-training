use leptos::prelude::*;

#[component]
pub fn ThemeToggle() -> impl IntoView {
    let (dark, set_dark) = signal(false);

    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <button class="rounded border border-current px-3 py-1.5"
                    on:click=move |_| set_dark.update(|d| *d = !*d)>
                {move || if dark.get() { "Switch to light" } else { "Switch to dark" }}
            </button>
        </div>
    }
}
