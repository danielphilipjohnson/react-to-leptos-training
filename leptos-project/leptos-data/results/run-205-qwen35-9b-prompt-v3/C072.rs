use leptos::prelude::*;

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);

    view! {
        <ThemeContext value=move || { dark.get(); } children=move |children| {
            view! {
                <div class={move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }}>
                    {children()}
                </div>
            }
        }>
            <ThemedButton />
        </ThemeContext>
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let theme_context = use_context::<ThemeContext>();

    let dark = move || theme_context.as_ref().unwrap().dark.get();
    let toggle = move |_| {
        theme_context.as_ref().unwrap().toggle.run();
    };

    view! {
        <button class="rounded border border-current px-3 py-1.5" on:click=move |_| toggle()>
            {move || if dark() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[derive(Clone)]
pub struct ThemeContext {
    pub dark: Readable<bool>,
    pub toggle: Callback<()>,
}