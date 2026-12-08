use leptos::prelude::*;

#[component]
pub fn NameInput() -> impl IntoView {
    let (name, set_name) = signal(String::new());

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Your name"
                   prop:value=move || name.get()
                   on:input=move |ev| set_name.set(event_target_value(&ev)) />
            <p class="mt-2 text-slate-700">
                {move || if name.get().is_empty() { "Hello, stranger!".to_string() } else { format!("Hello, {}!", name.get()) }}
            </p>
        </div>
    }
}
