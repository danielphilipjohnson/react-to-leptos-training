use leptos::prelude::*;

#[component]
pub fn EmailCheck() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let valid = Memo::new(move |_| {
        let e = email.get();
        e.contains('@') && e.contains('.')
    });

    view! {
        <div>
            <input type="email"
                   class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="you@example.com"
                   prop:value=move || email.get()
                   on:input=move |ev| set_email.set(event_target_value(&ev)) />
            <Show when=move || !email.get().is_empty()>
                <Show when=move || valid.get()
                      fallback=move || view! { <p class="mt-1 text-red-600">"Missing @ or ."</p> }>
                    <p class="mt-1 text-green-600">"Looks valid"</p>
                </Show>
            </Show>
        </div>
    }
}
