use leptos::prelude::*;

#[component]
pub fn PasswordStrength() -> impl IntoView {
    let (pw, set_pw) = signal(String::new());
    let strength = Memo::new(move |_| {
        let n = pw.get().len();
        if n == 0 { 0 } else if n < 6 { 1 } else if n < 10 { 2 } else { 3 }
    });

    view! {
        <div>
            <input type="password"
                   class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Password"
                   prop:value=move || pw.get()
                   on:input=move |ev| set_pw.set(event_target_value(&ev)) />
            <p class="mt-1 text-slate-700">
                "Strength: "
                {move || match strength.get() { 1 => "weak", 2 => "ok", 3 => "strong", _ => "" }}
            </p>
        </div>
    }
}
