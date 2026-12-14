use leptos::prelude::*;

#[component]
pub fn ThemedButton() -> impl IntoView {
    let dark = use_context::<ReadSignal<bool>>().expect("Theme context provided");
    let toggle = use_context::<Callback<()>>().expect("Toggle context provided");

    view! {
        <button class="rounded border border-current px-3 py-1.5" on:click=move |_| toggle.run(())
            >{move || if dark.get() { "Light mode" } else { "Dark mode" }}</button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    let toggle = Callback::new(move |_| set_dark.update(|d| *d = !*d));

    provide_context(dark);
    provide_context(toggle);

    view! {
        <ThemeContextProvider value=move || (dark.get(), toggle.clone())>
            <div class={move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }}>
                <ThemedButton />
            </div>
        </ThemeContextProvider>
    }
}

#[component]
pub fn ThemeContextProvider<F, C>(value: F, children: Children) -> impl IntoView
where
    F: Fn() -> (bool, Callback<()>),
    C: Fn() -> View,
{
    let (dark, toggle) = value();
    provide_context(dark);
    provide_context(toggle);
    view! { {children()} }
}