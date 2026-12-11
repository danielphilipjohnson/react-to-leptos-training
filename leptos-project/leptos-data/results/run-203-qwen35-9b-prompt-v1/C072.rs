use: {
  dark,
  toggle,
};

#[component]
fn ThemedButton() -> impl IntoView {
    let (dark, set_dark) = create_signal(false);

    let toggle = move || {
        set_dark.update(|d| !d);
    };

    view! {
        button
            class: "rounded border border-current px-3 py-1.5"
            on:click=moving(toggle)
            class:match dark.get() {
                true => "bg-slate-900 text-white",
                false => "bg-white text-slate-900",
            }
        { move || if dark.get() { "Light mode" } else { "Dark mode" } }
    }
}

#[component]
fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = create_signal(false);

    view! {
        div
            class:match dark.get() {
                true => "bg-slate-900 p-4 text-white",
                false => "bg-white p-4 text-slate-900",
            }
        { move || ThemedButton::view() }
    }
}