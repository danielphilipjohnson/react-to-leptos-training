use leptos::prelude::*;

#[derive(Clone, Copy)]
struct Theme {
    dark: bool,
}

impl Theme {
    fn toggle(&self) -> Self {
        Self { dark: !self.dark }
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let theme = use_context::<Theme>().unwrap_or(Theme { dark: false });
    view! {
        <button class="rounded border border-current px-3 py-1.5" on:click=move |_| {
            let new_theme = theme.toggle();
            provide_context(new_theme);
        }>
            {if theme.dark { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);

    provide_context(Theme { dark: dark.get() });

    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}