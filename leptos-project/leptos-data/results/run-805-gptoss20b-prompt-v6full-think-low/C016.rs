use leptos::prelude::*;

#[component]
pub fn ProfileForm() -> impl IntoView {
    let (first, set_first) = signal(String::new());
    let (last, set_last) = signal(String::new());

    let first_val = first.clone();
    let set_first_val = set_first.clone();
    let last_val = last.clone();
    let set_last_val = set_last.clone();

    view! {
        <form class="flex flex-col gap-2" on:submit=move |ev| ev.prevent_default()>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="First name"
                value=move || first_val.get()
                on:input=move |ev| set_first_val.set(event_target_value(&ev))
            />
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Last name"
                value=move || last_val.get()
                on:input=move |ev| set_last_val.set(event_target_value(&ev))
            />
            <p class="text-slate-700">
                Full name: {
                    move || {
                        let f = first.get();
                        let l = last.get();
                        let mut parts = Vec::new();
                        if !f.is_empty() { parts.push(f); }
                        if !l.is_empty() { parts.push(l); }
                        if parts.is_empty() { "—".to_string() } else { parts.join(" ") }
                    }
                }
            </p>
        </form>
    }
}