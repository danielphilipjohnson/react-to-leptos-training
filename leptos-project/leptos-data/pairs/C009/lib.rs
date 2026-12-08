use leptos::prelude::*;

#[component]
pub fn Subscribe() -> impl IntoView {
    let (subscribed, set_subscribed) = signal(false);

    view! {
        <label class="flex items-center gap-2 text-slate-700">
            <input type="checkbox"
                   prop:checked=move || subscribed.get()
                   on:change=move |ev| set_subscribed.set(event_target_checked(&ev)) />
            "Subscribe to newsletter"
        </label>
    }
}
