use leptos::prelude::*;

#[component]
pub fn PriceFormat() -> impl IntoView {
    let (cents, set_cents) = signal("1299".to_string());
    let dollars = Memo::new(move |_| format!("{:.2}", cents.get().parse::<f64>().unwrap_or(0.0) / 100.0));

    view! {
        <div class="flex items-center gap-2">
            <input type="number"
                   class="w-24 rounded border border-slate-300 px-3 py-1.5"
                   placeholder="cents"
                   prop:value=move || cents.get()
                   on:input=move |ev| set_cents.set(event_target_value(&ev)) />
            <span class="font-semibold text-slate-900">"$" {dollars}</span>
        </div>
    }
}
