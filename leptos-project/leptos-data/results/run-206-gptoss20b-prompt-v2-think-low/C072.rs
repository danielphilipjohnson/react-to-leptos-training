use leptos::prelude::*;

#[derive(Clone)]
pub struct Theme {
    pub dark: ReadSignal<bool>,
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
        <div class=move || if dark() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let theme = use_context::<Theme>().expect("ThemeProvider missing");
    let dark = theme.dark;
    let toggle = theme.toggle;
    view! {
        <button
            class="rounded border border-current px-3 py-1.5"
            on:click=move |_| toggle.call(())
        >
            {move || if dark() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}