use leptos::prelude::*;

#[component]
pub fn ProfileForm() -> impl IntoView {
    let (first, set_first) = signal(String::new());
    let (last, set_last) = signal(String::new());

    let full_name = move || {
        let f = first.get();
        let l = last.get();
        let mut parts = Vec::new();
        if !f.is_empty() { parts.push(f); }
        if !l.is_empty() { parts.push(l); }
        parts.join(" ")
    };

    view! {
        <form class="flex flex-col gap-2" on:submit=|e: leptos::ev::SubmitEvent| e.prevent_default()>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="First name"
                value=first
                on:input=move |ev: leptos::ev::InputEvent| {
                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                    set_first.set(input.value());
                }
            />
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Last name"
                value=last
                on:input=move |ev: leptos::ev::InputEvent| {
                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                    set_last.set(input.value());
                }
            />
            <p class="text-slate-700">"Full name: " {full_name() or "—".into()}</p>
        </form>
    }
}