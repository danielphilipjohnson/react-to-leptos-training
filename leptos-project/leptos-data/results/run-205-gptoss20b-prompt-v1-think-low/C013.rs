use leptos::*;

#[component]
pub fn IncrementButton(cx: Scope, on_click: Callback<MouseEvent>) -> impl IntoView {
    view! { cx,
        <button
            class="rounded bg-slate-900 px-3 py-1.5 text-white"
            on:click=on_click
        >
            "Increment"
        </button>
    }
}

#[component]
pub fn Parent(cx: Scope) -> impl IntoView {
    let (count, set_count) = create_signal(cx, 0);

    view! { cx,
        <div>
            <p class="text-slate-700">"Count: " {move || count.get().to_string()}</p>
            <IncrementButton
                on_click=Callback::new(move |_| set_count.update(|c| *c += 1))
            />
        </div>
    }
}