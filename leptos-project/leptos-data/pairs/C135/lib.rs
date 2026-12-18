use leptos::prelude::*;

#[component]
pub fn ComplexValidator() -> impl IntoView {
    let (username, set_username) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (confirm, set_confirm) = signal(String::new());
    let (touched_username, set_touched_username) = signal(false);
    let (touched_email, set_touched_email) = signal(false);
    let (touched_password, set_touched_password) = signal(false);
    let (touched_confirm, set_touched_confirm) = signal(false);

    let username_err = Memo::new(move |_| {
        let u = username.get();
        if u.len() < 3 {
            "Min 3 characters"
        } else if !u.chars().all(|c| c.is_alphanumeric()) {
            "Alphanumeric only"
        } else {
            ""
        }
    });
    let email_err = Memo::new(move |_| {
        let e = email.get();
        if !e.contains('@') || !e.contains('.') { "Invalid email" } else { "" }
    });
    let password_err = Memo::new(move |_| {
        let p = password.get();
        if p.len() < 8 {
            "Min 8 characters"
        } else if !p.chars().any(|c| c.is_ascii_digit()) {
            "Needs a number"
        } else {
            ""
        }
    });
    let confirm_err = Memo::new(move |_| {
        if confirm.get() != password.get() { "Passwords don't match" } else { "" }
    });

    let all_valid = Memo::new(move |_| {
        username_err.get().is_empty()
            && email_err.get().is_empty()
            && password_err.get().is_empty()
            && confirm_err.get().is_empty()
            && !username.get().is_empty()
            && !email.get().is_empty()
            && !password.get().is_empty()
            && !confirm.get().is_empty()
    });

    view! {
        <div>
            <input class=move || if touched_username.get() && !username_err.get().is_empty() {
                "block rounded border border-red-500 px-3 py-1.5"
            } else {
                "block rounded border border-slate-300 px-3 py-1.5"
            }
            placeholder="Username"
            prop:value=move || username.get()
            on:input=move |ev| set_username.set(event_target_value(&ev))
            on:blur=move |_| set_touched_username.set(true) />
            <Show when=move || touched_username.get() && !username_err.get().is_empty()>
                <p class="mt-1 text-sm text-red-600">{username_err}</p>
            </Show>

            <input type="email"
                   class=move || if touched_email.get() && !email_err.get().is_empty() {
                       "mt-2 block rounded border border-red-500 px-3 py-1.5"
                   } else {
                       "mt-2 block rounded border border-slate-300 px-3 py-1.5"
                   }
                   placeholder="Email"
                   prop:value=move || email.get()
                   on:input=move |ev| set_email.set(event_target_value(&ev))
                   on:blur=move |_| set_touched_email.set(true) />
            <Show when=move || touched_email.get() && !email_err.get().is_empty()>
                <p class="mt-1 text-sm text-red-600">{email_err}</p>
            </Show>

            <input type="password"
                   class=move || if touched_password.get() && !password_err.get().is_empty() {
                       "mt-2 block rounded border border-red-500 px-3 py-1.5"
                   } else {
                       "mt-2 block rounded border border-slate-300 px-3 py-1.5"
                   }
                   placeholder="Password"
                   prop:value=move || password.get()
                   on:input=move |ev| set_password.set(event_target_value(&ev))
                   on:blur=move |_| set_touched_password.set(true) />
            <Show when=move || touched_password.get() && !password_err.get().is_empty()>
                <p class="mt-1 text-sm text-red-600">{password_err}</p>
            </Show>

            <input type="password"
                   class=move || if touched_confirm.get() && !confirm_err.get().is_empty() {
                       "mt-2 block rounded border border-red-500 px-3 py-1.5"
                   } else {
                       "mt-2 block rounded border border-slate-300 px-3 py-1.5"
                   }
                   placeholder="Confirm password"
                   prop:value=move || confirm.get()
                   on:input=move |ev| set_confirm.set(event_target_value(&ev))
                   on:blur=move |_| set_touched_confirm.set(true) />
            <Show when=move || touched_confirm.get() && !confirm_err.get().is_empty()>
                <p class="mt-1 text-sm text-red-600">{confirm_err}</p>
            </Show>

            <button class="mt-3 rounded bg-slate-900 px-3 py-1.5 text-white"
                    disabled=move || !all_valid.get()>
                "Register"
            </button>
        </div>
    }
}
