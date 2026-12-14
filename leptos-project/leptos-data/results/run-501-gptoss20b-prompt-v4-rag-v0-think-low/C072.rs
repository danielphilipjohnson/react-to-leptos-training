use leptos::prelude::*;

#[component]
pub fn ThemedButton() -> impl IntoView {
    let ctx = use_context::<(Signal<bool>, Callback<()>)>().expect("ThemeContext not found");
    let (dark, toggle) = ctx;
    view! {
        <button class="rounded border border-current px-3 py-1.5"
                on:click=move |_| toggle.run(())
        >
            {move || if dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    let toggle = Callback::new(move |_| set_dark.update(|d| *d = !*d));
    provide_context((dark, toggle));
    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}
