use leptos::prelude::*;

#[component]
pub fn ThemeToggleButton() -> impl IntoView {
    let (dark, set_dark) = use_context::<(ReadSignal<bool>, WriteSignal<bool>)>()
        .expect("theme context");
    view! {
        <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_dark.update(|d| *d = !*d)>
            {move || if dark.get() { "Switch to Light" } else { "Switch to Dark" }}
        </button>
    }
}

#[component]
pub fn ThemePanel() -> impl IntoView {
    let (dark, _) = use_context::<(ReadSignal<bool>, WriteSignal<bool>)>()
        .expect("theme context");
    view! {
        <div class=move || if dark.get() {
            "mt-2 rounded bg-slate-900 p-4 text-white"
        } else {
            "mt-2 rounded bg-slate-100 p-4 text-slate-900"
        }>
            {move || if dark.get() { "Dark mode active" } else { "Light mode active" }}
        </div>
    }
}

#[component]
pub fn ThemeContext() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    provide_context((dark, set_dark));

    view! {
        <div>
            <ThemeToggleButton />
            <ThemePanel />
        </div>
    }
}
