use leptos::prelude::*;

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    provide_context((dark, move || set_dark.update(|d| *d = !*d)));

    view! {
        <Show when=move || dark.get() fallback=move || view! { <div class="bg-white p-4 text-slate-900"> </div> }>
            <div class="bg-slate-900 p-4 text-white">
                <ThemedButton />
            </div>
        </Show>
    }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
    let (dark, set_dark) = use_context::<(ReadSignal<bool>, Callback<()>)>().expect("ThemeContext provided");
    view! {
        <button class="rounded border border-current px-3 py-1.5" on:click=move |_| set_dark.run(())>
            {move || if dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}