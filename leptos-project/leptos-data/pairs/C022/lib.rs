use leptos::prelude::*;

#[component]
pub fn TempConverter() -> impl IntoView {
    let (celsius, set_celsius) = signal("0".to_string());
    let fahrenheit = Memo::new(move |_| {
        let c: f64 = celsius.get().parse().unwrap_or(0.0);
        (c * 9.0 / 5.0 + 32.0).round() as i64
    });

    view! {
        <div class="flex items-center gap-2">
            <input type="number"
                   class="w-24 rounded border border-slate-300 px-3 py-1.5"
                   prop:value=move || celsius.get()
                   on:input=move |ev| set_celsius.set(event_target_value(&ev)) />
            <span class="text-slate-700">"°C ="</span>
            <span class="font-semibold text-slate-900">{fahrenheit}"°F"</span>
        </div>
    }
}
