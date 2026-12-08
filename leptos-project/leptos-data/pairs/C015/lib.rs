use leptos::prelude::*;

#[component]
pub fn PasswordToggle() -> impl IntoView {
    let (visible, set_visible) = signal(false);

    view! {
        <div class="flex items-center gap-2">
            <input type=move || if visible.get() { "text" } else { "password" }
                   class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Password" />
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_visible.update(|v| *v = !*v)>
                {move || if visible.get() { "Hide" } else { "Show" }}
            </button>
        </div>
    }
}
