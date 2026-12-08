use leptos::prelude::*;

#[component]
pub fn ValidationSummary() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (pw, set_pw) = signal(String::new());
    let errors = Memo::new(move |_| {
        let mut v = Vec::new();
        if !email.get().contains('@') {
            v.push("Email invalid".to_string());
        }
        if pw.get().len() < 6 {
            v.push("Password too short".to_string());
        }
        v
    });

    view! {
        <form class="flex flex-col gap-2" on:submit=move |ev| ev.prevent_default()>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Email"
                   prop:value=move || email.get()
                   on:input=move |ev| set_email.set(event_target_value(&ev)) />
            <input type="password"
                   class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Password"
                   prop:value=move || pw.get()
                   on:input=move |ev| set_pw.set(event_target_value(&ev)) />
            <Show when=move || !errors.get().is_empty()>
                <ul class="list-disc pl-5 text-red-600">
                    <For each=move || errors.get()
                         key=|e| e.clone()
                         children=move |e| view! { <li>{e}</li> } />
                </ul>
            </Show>
        </form>
    }
}
