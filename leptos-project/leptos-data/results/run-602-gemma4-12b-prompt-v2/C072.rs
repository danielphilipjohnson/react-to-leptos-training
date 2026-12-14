use leptos::prelude::*;
use leptos::html::Html;

#[derive(Clone, Debug)]
struct ThemeContext {
    dark: RwSignal<bool>,
    toggle: impl Fn() + 'static,
}

impl ThemeContext {
    fn new(dark: RwSignal<bool>, toggle: impl Fn() + 'static) -> Self {
        Self { dark, toggle }
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let context = use_context::<ThemeContext>();

    let content = move || {
        if let Some(ctx) = context {
            if ctx.dark.get() {
                "Light mode".to_string()
            } else {
                "Dark mode".to_string()
            }
        } else {
            "Theme Error".to_string()
        }
    };

    view! {
        <button
            class="rounded border border-current px-3 py-1.5"
            on:click=move |_| {
                if let Some(ctx) = context {
                    (ctx.toggle)();
                }
            }
        >
            {move || content()}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    
    let toggle = move || {
        set_dark.update(|d| *d = !*d);
    };

    provide_context(ThemeContext::new(dark.into_signal(), toggle));

    let container_class = move || {
        if dark.get() {
            "bg-slate-900 p-4 text-white".to_string()
        } else {
            "bg-white p-4 text-slate-900".to_string()
        }
    };

    view! {
        <div class=container_class>
            <ThemedButton />
        </div>
    }
}