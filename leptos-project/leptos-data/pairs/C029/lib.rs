use leptos::prelude::*;

#[component]
pub fn CounterReset() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <div class="flex items-center gap-2">
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_count.update(|n| *n += 1)>
                "Count: " {count}
            </button>
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    on:click=move |_| set_count.set(0)>
                "Reset"
            </button>
        </div>
    }
}
