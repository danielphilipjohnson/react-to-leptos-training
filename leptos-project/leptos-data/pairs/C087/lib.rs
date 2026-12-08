use leptos::prelude::*;

#[component]
pub fn PriceRangeFilter() -> impl IntoView {
    let (max, set_max) = signal(50u32);
    let products = vec![
        ("Cheap".to_string(), 5u32),
        ("Mid".to_string(), 20),
        ("Expensive".to_string(), 100),
    ];
    let visible = Memo::new(move |_| {
        products
            .iter()
            .filter(|p| p.1 <= max.get())
            .cloned()
            .collect::<Vec<_>>()
    });

    view! {
        <div>
            <input type="range"
                   min="0"
                   max="100"
                   class="w-40"
                   prop:value=move || max.get().to_string()
                   on:input=move |ev| set_max.set(event_target_value(&ev).parse().unwrap_or(0)) />
            <p class="mt-1 text-sm text-slate-500">"max $" {max}</p>
            <ul class="mt-1 list-disc pl-5 text-slate-700">
                <For each=move || visible.get()
                     key=|p| p.0.clone()
                     children=move |(name, price)| view! { <li>{name} " ($" {price} ")"</li> } />
            </ul>
        </div>
    }
}
