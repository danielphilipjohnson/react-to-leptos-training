use leptos::*;

#[component]
pub fn ProfileForm(cx: Scope) -> impl IntoView {
    let (first, set_first) = create_signal(cx, String::new());
    let (last, set_last) = create_signal(cx, String::new());

    let full_name = move || {
        let f = first.get();
        let l = last.get();
        let mut parts = Vec::new();
        if !f.is_empty() {
            parts.push(f);
        }
        if !l.is_empty() {
            parts.push(l);
        }
        parts.join(" ")
    };

    view! { cx,
        <form
            class="flex flex-col gap-2"
            on:submit=move |ev: ev::SubmitEvent| {
                ev.prevent_default();
            }
        >
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="First name"
                prop:value=first
                on:input=move |ev: ev::InputEvent| {
                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                    set_first(input.value());
                }
            />
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Last name"
                prop:value=last
                on:input=move |ev: ev::InputEvent| {
                    let input: web_sys::HtmlInputElement = ev.target_unchecked_into();
                    set_last(input.value());
                }
            />
            <p class="text-slate-700">
                "Full name: "
                {move || full_name().clone_or_default().unwrap_or_else(|| "—".to_string())}
            </p>
        </form>
    }
}