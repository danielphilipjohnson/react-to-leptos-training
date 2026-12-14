use leptos::prelude::*;

#[component]
pub fn IncrementButton(on_click: &dyn Fn()) -> impl IntoView {
    view! {
        <button
            class="rounded bg-slate-900 px-3 py-1.5 text-white"
            on:click=move |_| {
                on_click();
            }
        >
            "Increment"
        </button>
    }
}

#[component]
pub fn Parent() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <div>
            <p class="text-slate-700">"Count: " {count}</p>
            <IncrementButton on_click=move || {
                set_count.update(|c| *c += 1);
            } />
        </div>
    }
}