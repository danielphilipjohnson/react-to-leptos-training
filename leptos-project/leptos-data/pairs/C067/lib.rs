use leptos::prelude::*;

#[component]
pub fn PasswordMatch() -> impl IntoView {
    let (a, set_a) = signal(String::new());
    let (b, set_b) = signal(String::new());
    let label = Memo::new(move |_| {
        if b.get().is_empty() {
            String::new()
        } else if !a.get().is_empty() && a.get() == b.get() {
            "Match".to_string()
        } else {
            "No match".to_string()
        }
    });
    let ok = Memo::new(move |_| label.get() == "Match");

    view! {
        <div class="flex flex-col gap-2">
            <input type="password"
                   class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Password"
                   prop:value=move || a.get()
                   on:input=move |ev| set_a.set(event_target_value(&ev)) />
            <input type="password"
                   class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Repeat"
                   prop:value=move || b.get()
                   on:input=move |ev| set_b.set(event_target_value(&ev)) />
            <Show when=move || !b.get().is_empty()>
                <p class=move || if ok.get() { "text-green-600" } else { "text-red-600" }>{label}</p>
            </Show>
        </div>
    }
}
