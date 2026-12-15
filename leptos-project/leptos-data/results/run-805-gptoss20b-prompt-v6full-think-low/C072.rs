use leptos::prelude::*;

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    provide_context((dark, set_dark));
    view! {
        <ThemeContextProvider>
            <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
                <ThemedButton />
            </div>
        </ThemeContextProvider>
    }
}

#[component]
fn ThemeContextProvider(children: Children) -> impl IntoView {
    view! { {children()} }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let (dark, set_dark) = use_context::<(ReadSignal<bool>, WriteSignal<bool>)>().expect("Theme context provided");
    view! {
        <button class="rounded border border-current px-3 py-1.5" on:click=move |_| set_dark.update(|d| *d = !*d)>
            {move || if dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}