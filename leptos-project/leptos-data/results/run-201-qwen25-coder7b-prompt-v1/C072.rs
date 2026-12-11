```rust
use leptos::*;

#[derive(Clone, Copy)]
struct Theme {
    dark: bool,
}

#[derive(Clone, Copy)]
struct ThemeActions {
    toggle: Box<dyn Fn()>,
}

#[component]
fn ThemedButton(cx: Scope) -> Element {
    let theme = use_context::<Theme>(cx).unwrap();
    let toggle = use_context::<ThemeActions>(cx).unwrap().toggle;

    view! {
        cx,
        <button
            class="rounded border border-current px-3 py-1.5"
            on:click=toggle
        >
            {if theme.dark { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
fn ThemeProvider(cx: Scope) -> Element {
    let (dark, set_dark) = create_signal(cx, false);

    let theme = Theme { dark: dark.get() };
    let toggle = move || set_dark.update(|d| *d = !*d);

    provide_context(cx, Theme { dark: dark.get() });
    provide_context(cx, ThemeActions { toggle: Box::new(toggle) });

    view! {
        cx,
        <div class=if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}
```