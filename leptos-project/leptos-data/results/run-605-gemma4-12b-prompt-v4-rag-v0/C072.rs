use leptos::prelude::*;

#[component]
pub fn ThemedButton() -> impl IntoView {
    let context = use_context::<ThemeContext>().expect("ThemeContext not provided");
    
    view! {
        <button class="rounded border border-current px-3 py-1.5" 
                on:click=move |_| context.toggle.run()>
            {move || if context.dark.get() { "Light mode" } else { "Dark mode" }}
        </button>
    }
}

#[component]
pub fn ThemeProvider() -> impl IntoView {
    let (dark, set_dark) = signal(false);
    
    let toggle = move || set_dark.update(|d| *d = !*d);
    
    provide_context(ThemeContext {
        dark: dark.clone(),
        toggle: toggle.clone(),
    });

    view! {
        <div class=move || if dark.get() { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" }>
            <ThemedButton />
        </div>
    }
}

#[derive(Clone, Debug)]
pub struct ThemeContext {
    pub dark: ReadSignal<bool>,
    pub toggle: Callback<()>,
}