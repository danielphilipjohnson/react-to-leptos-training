use leptos::prelude::*;

#[derive(Clone, Debug)]
struct ThemeContext {
    dark: RwSignal<bool>,
    toggle: impl Fn() + 'static,
}

impl ThemeContext {
    fn new() -> Self {
        Self {
            dark: signal(false),
            toggle: || {},
        }
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let context = use_context::<ThemeContext>().expect("ThemeContext not found");
    
    let toggle = context.toggle;
    let dark = context.dark;

    view! {
        <button 
            class="rounded border border-current px-3 py-1.5" 
            on:click=move |_| toggle()
        >
            {move || if dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    
    let toggle = move || set_dark.update(|d| *d = !*d);
    
    let context = ThemeContext {
        dark: dark.into_signal(), // Note: In Leptos 0.9, we'd usually pass the signal directly or a wrapper
        toggle: toggle,
    };
    
    // Since we need to provide the context, we use provide_context
    provide_context(context);

    let bg_class = move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" };

    view! {
        <div class=bg_class>
            <ThemedButton />
        </div>
    }
}