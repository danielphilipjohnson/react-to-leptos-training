use leptos::prelude::*;

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);

    view! {
        <ThemeContext value=move || { dark.get(); } children=move |children| {
            view! {
                <div class={move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }}>
                    <ThemedButton />
                    {children()}
                </div>
            }
        }>
        </ThemeContext>
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let theme_context = use_context::<ThemeContext>();

    let dark = move || theme_context.map(|ctx| ctx.dark.get());
    let toggle = move |_| {
        if let Some(ctx) = theme_context.as_ref() {
            set_dark.update(|d| *d = !d.get());
        }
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
}

impl ThemeContext {
    pub fn new(dark: bool) -> Self {
        Self { dark: readable_signal(dark) }
    }
}