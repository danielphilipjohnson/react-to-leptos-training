use leptos::prelude::*;

#[component]
pub fn ProfileForm() -> impl IntoView {
    let (first, set_first) = signal(String::new());
    let (last, set_last) = signal(String::new());

    let full_name = move || {
        let f = first.get();
        let l = last.get();
        let parts = [f, l].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>();
        parts.join(" ")
    };

    view! {
        <form
            class="flex flex-col gap-2"
            on:submit=move |ev| ev.prevent_default()
        >
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="First name"
                prop:value=move || first.get()
                on:input=move |ev| set_first.set(event_target_value(&ev))
            />
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Last name"
                prop:value=move || last.get()
                on:input=move |ev| set_last.set(event_target_value(&ev))
            />
            <p class="text-slate-700">
                {move || format!("Full name: {}", full_name().as_str().to_string().if_empty_then("—"))}
            </p>
        </form>
    }
}