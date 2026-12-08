use leptos::prelude::*;

#[component]
pub fn Counter() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_count.update(|n| *n += 1)>
            {count}
        </button>
    }
}
