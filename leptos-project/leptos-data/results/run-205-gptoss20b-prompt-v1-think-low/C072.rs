use leptos::*;
use leptos::context::{ContextProvider, use_context};

#[derive(Clone)]
pub struct ThemeContext {
    pub dark: ReadSignal<bool>,
    pub toggle: Callback<()>,
}

#[component]
pub fn ThemeProvider(cx: Scope, children: Children) -> impl IntoView {
    let (dark, set_dark) = create_signal(cx, false);
    let toggle = Callback::new(move |_| set_dark.update(|d| *d = !*d));

    let ctx = ThemeContext {
        dark,
        toggle,
    };

    view! { cx,
        <ContextProvider ctx={ctx}>
            <div class={move || if ctx.dark() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }}>
                {children()}
            </div>
        </ContextProvider>
    }
}

#[component]
pub fn ThemedButton(cx: Scope) -> impl IntoView {
    let ctx = use_context::<ThemeContext>(cx).expect("ThemeContext not found");
    view! { cx,
        <button
            class="rounded border border-current px-3 py-1.5"
            on:click=ctx.toggle
        >
            {move || if ctx.dark() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}