```rust
use leptos::*;

#[derive(Clone, Copy)]
struct ThemeContext {
    dark: RwSignal<bool>,
    toggle: impl Fn() + 'static,
}

#[component]
fn ThemedButton() {
    let context = use_context::<ThemeContext>().expect("No ThemeContext provided");
    
    let on_click = move |_| {
        (context.toggle)();
    };

    view! {
        <button 
            class="rounded border border-current px-3 py-1.5" 
            on:click=on_click
        >
            {move || if context.dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = create_signal(false);
    
    let toggle = move || {
        set_dark.update(|d| *d = !*d);
    };

    provide_context(ThemeContext {
        dark,
        toggle: toggle,
    });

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
```