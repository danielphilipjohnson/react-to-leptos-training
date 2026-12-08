use leptos::prelude::*;

#[component]
pub fn Stepper() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <div class="flex items-center gap-2">
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    disabled=move || count.get() <= 0
                    on:click=move |_| set_count.update(|n| *n -= 1)>
                "-"
            </button>
            <span class="w-8 text-center">{count}</span>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    disabled=move || count.get() >= 10
                    on:click=move |_| set_count.update(|n| *n += 1)>
                "+"
            </button>
        </div>
    }
}
