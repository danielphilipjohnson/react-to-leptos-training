use leptos::prelude::*;

#[component]
pub fn Quantity() -> impl IntoView {
    let (qty, set_qty) = signal(1u32);

    view! {
        <div class="flex items-center gap-2">
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    disabled=move || qty.get() <= 1
                    on:click=move |_| set_qty.update(|q| *q -= 1)>
                "-"
            </button>
            <span class="w-8 text-center">{qty}</span>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_qty.update(|q| *q += 1)>
                "+"
            </button>
        </div>
    }
}
