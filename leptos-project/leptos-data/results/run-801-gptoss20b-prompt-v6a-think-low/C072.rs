use leptos::prelude::*;

#[derive(Clone)]
pub struct Theme {
    pub dark: ReadSignal<bool>,
    pub toggle: Callback<()>,
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let theme = use_context::<Theme>().expect("Theme context not found");
    let dark = theme.dark.clone();
    let toggle = theme.toggle.clone();
    view! {
        <button
            class="rounded border border-current px-3 py-1.5"
            on:click=move |_| toggle.run(())
        >
            {move || if dark.get() { "Light mode".to_string() } else { "Dark mode".to_string() }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    let toggle = Callback::new(move |_| set_dark.update(|d| *d = !*d));
    provide_context(Theme { dark: dark.clone(), toggle });
    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}