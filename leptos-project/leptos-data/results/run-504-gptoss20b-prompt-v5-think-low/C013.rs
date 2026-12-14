use leptos::prelude::*;

#[component]
pub fn IncrementButton(on_click: Callback<()>) -> impl IntoView {
    view! {
        <button
            class="rounded bg-slate-900 px-3 py-1.5 text-white"
            on:click=move |_| on_click.run(())
        >
            "Increment"
        </button>
    }
}

#[component]
pub fn Parent() -> impl IntoView {
    let (count, set_count) = signal(0);
    let increment = Callback::new(move |_| set_count.update(|n| *n += 1));
    view! {
        <div>
            <p class="text-slate-700">
                "Count: "
                {count}
            </p>
            <IncrementButton on_click=increment />
        </div>
    }
}