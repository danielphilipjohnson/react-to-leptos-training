use leptos::prelude::*;

#[component]
fn ThemedButton() -> impl IntoView {
    let (dark, set_dark) = use_context::<(ReadSignal<bool>, WriteSignal<bool>)>()
        .expect("theme context provided");

    view! {
        <button class="rounded border border-current px-3 py-1.5"
                on:click=move |_| set_dark.update(|d| *d = !*d)>
            {move || if dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let theme = signal(false);
    provide_context(theme);

    view! {
        <div class=move || if theme.0.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}
