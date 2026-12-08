use leptos::prelude::*;

#[component]
pub fn CustomStepper(step: i32) -> impl IntoView {
    let (value, set_value) = signal(0i32);

    view! {
        <div class="flex items-center gap-2">
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    on:click=move |_| set_value.update(|v| *v -= step)>
                "-" {step}
            </button>
            <span class="w-8 text-center">{value}</span>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_value.update(|v| *v += step)>
                "+" {step}
            </button>
        </div>
    }
}
