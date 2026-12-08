use leptos::prelude::*;

#[component]
pub fn DismissableAlert() -> impl IntoView {
    let (show, set_show) = signal(true);

    view! {
        <div>
            <Show when=move || show.get()>
                <div class="flex items-center justify-between rounded bg-amber-100 px-4 py-2 text-amber-900">
                    <span>"Update available"</span>
                    <button class="font-bold" on:click=move |_| set_show.set(false)>"x"</button>
                </div>
            </Show>
            <Show when=move || !show.get()>
                <button class="rounded bg-slate-200 px-3 py-1.5" on:click=move |_| set_show.set(true)>
                    "Show again"
                </button>
            </Show>
        </div>
    }
}
