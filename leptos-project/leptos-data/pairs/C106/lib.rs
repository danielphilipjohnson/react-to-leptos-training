use leptos::prelude::*;

#[component]
pub fn SignupFlow() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (confirm, set_confirm) = signal(String::new());
    let (submitted, set_submitted) = signal(false);

    let email_ok = Memo::new(move |_| {
        let e = email.get();
        e.contains('@') && e.contains('.')
    });
    let passwords_match = Memo::new(move |_| {
        let p = password.get();
        let c = confirm.get();
        p == c && !p.is_empty()
    });
    let show_mismatch = Memo::new(move |_| {
        !confirm.get().is_empty() && password.get() != confirm.get()
    });
    let can_submit = Memo::new(move |_| email_ok.get() && passwords_match.get());

    view! {
        <div>
            <Show when=move || submitted.get()
                  fallback=move || view! {
                      <div>
                          <input type="email"
                                 class="block rounded border border-slate-300 px-3 py-1.5"
                                 placeholder="Email"
                                 prop:value=move || email.get()
                                 on:input=move |ev| set_email.set(event_target_value(&ev)) />
                          <input type="password"
                                 class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                                 placeholder="Password"
                                 prop:value=move || password.get()
                                 on:input=move |ev| set_password.set(event_target_value(&ev)) />
                          <input type="password"
                                 class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                                 placeholder="Confirm password"
                                 prop:value=move || confirm.get()
                                 on:input=move |ev| set_confirm.set(event_target_value(&ev)) />
                          <Show when=move || show_mismatch.get()>
                              <p class="mt-1 text-red-600">"Passwords do not match"</p>
                          </Show>
                          <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                  disabled=move || !can_submit.get()
                                  on:click=move |_| set_submitted.set(true)>
                              "Sign up"
                          </button>
                      </div>
                  }>
                <p class="text-green-600">"Account created for " {email} "!"</p>
            </Show>
        </div>
    }
}
