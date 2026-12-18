use leptos::prelude::*;

#[component]
pub fn QuantitySelector() -> impl IntoView {
    let (qty, set_qty) = signal(1u32);
    let unit_price = 9.99f64;

    let total = Memo::new(move |_| qty.get() as f64 * unit_price);
    let at_max = Memo::new(move |_| qty.get() >= 10);
    let at_min = Memo::new(move |_| qty.get() <= 1);

    view! {
        <div>
            <div class="flex items-center gap-2">
                <button class="rounded bg-slate-200 px-3 py-1.5"
                        disabled=move || at_min.get()
                        on:click=move |_| set_qty.update(|q| *q = q.saturating_sub(1).max(1))>
                    "−"
                </button>
                <span class="w-8 text-center font-mono">{qty}</span>
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        disabled=move || at_max.get()
                        on:click=move |_| set_qty.update(|q| *q = (*q + 1).min(10))>
                    "+"
                </button>
            </div>
            <div class="mt-2 flex gap-2">
                {[1u32, 5, 10].iter().map(|preset| view! {
                    <button class="rounded border border-slate-300 px-3 py-1 text-sm text-slate-700"
                            on:click=move |_| set_qty.set(*preset)>
                        {*preset}
                    </button>
                }).collect_view()}
            </div>
            <p class="mt-2 text-slate-700">
                "Total: " <span class="font-bold">"$" {move || format!("{:.2}", total.get())}</span>
            </p>
            <Show when=move || at_max.get()>
                <p class="mt-1 text-sm text-red-600">"Max reached"</p>
            </Show>
        </div>
    }
}
