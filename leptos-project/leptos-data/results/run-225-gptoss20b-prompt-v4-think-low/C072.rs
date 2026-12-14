use leptos::prelude::*;

#[derive(Clone)]
pub struct Theme {
    pub dark: Signal<bool>,
    pub toggle: Callback<()>,
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    let toggle = Callback::new(move |_| set_dark.update(|d| *d = !*d));
    let theme = Theme {
        dark,
        toggle,
    };
    provide_context(theme);
    view! {
        <ThemeContextProvider>
            <div class={move || if theme.dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }}>
                <ThemedButton />
            </div>
        </ThemeContextProvider>
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let theme = use_context::<Theme>().expect("Theme context not found");
    view! {
        <button class="rounded border border-current px-3 py-1.5" on:click=move |_| theme.toggle.run(())
            >
            {move || if theme.dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeContextProvider(children: Children) -> impl IntoView {
    view! { {children()} }
}