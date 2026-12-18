use leptos::prelude::*;

#[component]
pub fn PriceCalculator() -> impl IntoView {
    let (price, set_price) = signal(10.0f64);
    let (quantity, set_quantity) = signal(1u32);
    let (discount, set_discount) = signal(0u32);

    let subtotal = Memo::new(move |_| price.get() * quantity.get() as f64);
    let discount_amount = Memo::new(move |_| subtotal.get() * discount.get() as f64 / 100.0);
    let total = Memo::new(move |_| subtotal.get() - discount_amount.get());

    view! {
        <div>
            <div class="flex items-center gap-2">
                <label class="text-slate-700">"Price: $"</label>
                <input type="number"
                       class="w-20 rounded border border-slate-300 px-2 py-1"
                       prop:value=move || price.get().to_string()
                       on:input=move |ev| {
                           let v = event_target_value(&ev).parse::<f64>().unwrap_or(0.0);
                           set_price.set(v.max(0.0));
                       } />
            </div>
            <div class="mt-2 flex items-center gap-2">
                <label class="text-slate-700">"Qty:"</label>
                <button class="rounded bg-slate-200 px-2 py-1"
                        on:click=move |_| set_quantity.update(|q| *q = q.saturating_sub(1).max(1))>
                    "−"
                </button>
                <span class="w-8 text-center">{quantity}</span>
                <button class="rounded bg-slate-200 px-2 py-1"
                        on:click=move |_| set_quantity.update(|q| *q = (*q + 1).min(99))>
                    "+"
                </button>
            </div>
            <div class="mt-2 flex items-center gap-2">
                <label class="text-slate-700">"Discount %:"</label>
                <input type="number"
                       class="w-20 rounded border border-slate-300 px-2 py-1"
                       prop:value=move || discount.get().to_string()
                       on:input=move |ev| {
                           let v = event_target_value(&ev).parse::<u32>().unwrap_or(0);
                           set_discount.set(v.min(100));
                       } />
            </div>
            <div class="mt-3 text-slate-700">
                <p>"Subtotal: $" {move || format!("{:.2}", subtotal.get())}</p>
                <p>"Discount: −$" {move || format!("{:.2}", discount_amount.get())}</p>
                <p class="font-bold">"Total: $" {move || format!("{:.2}", total.get())}</p>
            </div>
        </div>
    }
}
