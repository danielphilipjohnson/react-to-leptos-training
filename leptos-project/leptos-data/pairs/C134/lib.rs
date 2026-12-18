use leptos::prelude::*;

#[component]
pub fn MultiResource() -> impl IntoView {
    let (refresh_key, set_refresh_key) = signal(0u32);

    let profile = AsyncDerived::new_unsync(move || {
        let _ = refresh_key.get();
        async move {
            ("Alice".to_string(), "alice@example.com".to_string())
        }
    });

    let settings = AsyncDerived::new_unsync(move || {
        let _ = refresh_key.get();
        async move {
            ("dark".to_string(), true)
        }
    });

    view! {
        <div>
            <button class="mb-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_refresh_key.update(|k| *k += 1)>
                "Refresh all"
            </button>
            <div class="rounded border border-slate-300 p-3">
                <h3 class="font-semibold text-slate-700">"Profile"</h3>
                <Show when=move || profile.get().is_none()
                      fallback=move || view! {
                          <p class="text-slate-700">
                              {move || profile.get().map(|(n, e)| format!("{} — {}", n, e)).unwrap_or_default()}
                          </p>
                      }>
                    <p class="text-slate-400">"Loading profile..."</p>
                </Show>
            </div>
            <div class="mt-2 rounded border border-slate-300 p-3">
                <h3 class="font-semibold text-slate-700">"Settings"</h3>
                <Show when=move || settings.get().is_none()
                      fallback=move || view! {
                          <p class="text-slate-700">
                              {move || settings.get().map(|(t, n)| format!("Theme: {} — Notifications: {}", t, if n { "on" } else { "off" })).unwrap_or_default()}
                          </p>
                      }>
                    <p class="text-slate-400">"Loading settings..."</p>
                </Show>
            </div>
        </div>
    }
}
