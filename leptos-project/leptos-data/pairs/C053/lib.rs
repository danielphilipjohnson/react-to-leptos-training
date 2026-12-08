use leptos::prelude::*;

#[component]
pub fn ClampedNumber() -> impl IntoView {
    let (text, set_text) = signal("5".to_string());
    let clamped = Memo::new(move |_| text.get().parse::<i64>().unwrap_or(0).clamp(0, 10));

    view! {
        <div class="flex items-center gap-2">
            <input type="number"
                   class="w-24 rounded border border-slate-300 px-3 py-1.5"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <span class="text-slate-700">"clamped: " {clamped}</span>
        </div>
    }
}
