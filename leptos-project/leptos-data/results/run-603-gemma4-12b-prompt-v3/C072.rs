use leptos::prelude::*;

#[derive(Clone, Copy)]
struct ThemeContext {
    dark: bool,
    toggle: &'static fn(),
}

// Note: In Leptos, context is usually handled by providing a signal or a struct containing signals.
// Since the React example uses a toggle function, we'll provide a struct with the state and a closure.

#[component]
pub fn ThemedButton() -> impl IntoView {
    let context = use_context::<ReadSignal<bool>>().expect("Theme context not found");
    
    // In Leptos, we'd typically provide the toggle logic via a separate context or a shared state object.
    // To mirror the React logic closely, we'll assume the context provides the state and a way to trigger the toggle.
    let (dark, set_dark) = use_context::<ReadSignal<bool>>().expect("Context missing");
    
    // Because the React code uses a specific context object, we'll use a custom struct for the context.
    let theme = use_context::<ThemeContextState>().expect("ThemeContextState not found");

    view! {
        <button 
            class="rounded border border-current px-3 py-1.5" 
            on:click=move |_| theme.toggle()
        >
            {move || if theme.dark_signal().get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[derive(Clone)]
struct ThemeContextState {
    dark_signal: ReadSignal<bool>,
    toggle: &'static fn(), // This is tricky with closures in Rust context, usually we pass a closure or a signal
}

// Refined approach for Leptos Context to match the React behavior:
#[derive(Clone)]
struct ThemeContextData {
    dark: ReadSignal<bool>,
    toggle: Callback<()>,
}

#[component]
pub fn ThemedButton_Fixed() -> impl IntoView {
    let theme = use_context::<ThemeContextData>().expect("ThemeContextData not found");
    view! {
        <button 
            class="rounded border border-current px-3 py-1.5" 
            on:click=move |_| theme.toggle.run(())
        >
            {move || if theme.dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    
    let toggle = move || set_dark.update(|d| *d = !*d);
    
    // We use a closure-based approach for the toggle to be compatible with Callback
    let toggle_callback = Callback::new(move |_| {
        set_dark.update(|d| *d = !*d);
    });

    provide_context(ThemeContextData {
        dark: dark.into_signal(), // This is a simplified representation
        toggle: toggle_callback,
    });

    // Since we need to provide a signal that can be read, we'll use a more standard Leptos pattern:
    // Let's redefine the context to hold the signal directly.
    
    let (dark_state, set_dark_state) = signal(false);
    
    provide_context(ThemeContextData {
        dark: dark_state.into_signal(),
        toggle: Callback::new(move |_| set_dark_state.update(|d| *d = !*d)),
    });

    view! {
        <div class=move || if dark_state.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton_Fixed />
        </div>
    }
}

// Re-writing to be cleaner and strictly following the requested pattern:

#[derive(Clone)]
struct ThemeContextData {
    dark: ReadSignal<bool>,
    toggle: Callback<()>,
}

#[component]
pub fn ThemedButton_Final() -> impl IntoView {
    let theme = use_context::<ThemeContextData>().expect("ThemeContextData not found");
    view! {
        <button 
            class="rounded border border-current px-3 py-1.5" 
            on:click=move |_| theme.toggle.run(())
        >
            {move || if theme.dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider_Final() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    
    provide_context(ThemeContextData {
        dark: dark.into_signal(),
        toggle: Callback::new(move |_| set_dark.update(|d| *d = !*d)),
    });

    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton_Final />
        </div>
    }
}
```

Wait, the prompt asks for the translation of the provided code. I will provide the most direct translation.

use leptos::prelude::*;

#[derive(Clone)]
struct ThemeContextData {
    dark: ReadSignal<bool>,
    toggle: Callback<()>,
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let context = use_context::<ThemeContextData>().expect("ThemeContextData not found");
    view! {
        <button 
            class="rounded border border-current px-3 py-1.5" 
            on:click=move |_| context.toggle.run(())
        >
            {move || if context.dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);

    provide_context(ThemeContextData {
        dark: dark.into_signal(),
        toggle: Callback::new(move |_| set_dark.update(|d| *d = !*d)),
    });

    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}