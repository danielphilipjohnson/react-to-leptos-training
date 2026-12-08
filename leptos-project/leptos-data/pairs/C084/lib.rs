use leptos::prelude::*;

#[component]
pub fn ResourceError() -> impl IntoView {
    let (q, set_q) = signal("ok".to_string());
    let res = AsyncDerived::new_unsync(move || {
        let qq = q.get();
        async move {
            if qq == "fail" {
                Err("Failed to load".to_string())
            } else {
                Ok(format!("data for {qq}"))
            }
        }
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   prop:value=move || q.get()
                   on:input=move |ev| set_q.set(event_target_value(&ev)) />
            <Show when=move || res.get().is_none()>
                <p class="mt-1 text-slate-500">"Loading"</p>
            </Show>
            <Show when=move || matches!(res.get(), Some(Err(_)))>
                <p class="mt-1 text-red-600">"Failed to load"</p>
            </Show>
            <Show when=move || matches!(res.get(), Some(Ok(_)))>
                <p class="mt-1 text-slate-700">{move || match res.get() { Some(Ok(d)) => d, _ => String::new() }}</p>
            </Show>
        </div>
    }
}
