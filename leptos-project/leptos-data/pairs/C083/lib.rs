use leptos::prelude::*;

#[component]
fn Label() -> impl IntoView {
    let lang = use_context::<ReadSignal<String>>().expect("lang context provided");

    view! {
        <p class="text-slate-700">{move || if lang.get() == "en" { "Hello" } else { "Bonjour" }}</p>
    }
}

#[component]
pub fn LangSwitcher() -> impl IntoView {
    let (lang, set_lang) = signal("en".to_string());
    provide_context(lang);

    view! {
        <div>
            <Label />
            <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_lang.update(|l| *l = if *l == "en" { "fr".to_string() } else { "en".to_string() })>
                "Toggle language"
            </button>
        </div>
    }
}
