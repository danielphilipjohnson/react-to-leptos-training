use leptos::prelude::*;

#[component]
pub fn ColorButton(on_pick: Callback<String>) -> impl IntoView {
    view! {
        <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| on_pick.run("teal".to_string())>
            "Pick teal"
        </button>
    }
}

#[component]
pub fn ResetButton(on_reset: Callback<()>) -> impl IntoView {
    view! {
        <button class="rounded bg-slate-200 px-3 py-1.5"
                on:click=move |_| on_reset.run(())>
            "Reset count"
        </button>
    }
}

#[component]
pub fn CallbackChain() -> impl IntoView {
    let (last_color, set_last_color) = signal("none".to_string());
    let (count, set_count) = signal(0u32);

    let handle_pick = Callback::new(move |color: String| {
        set_last_color.set(color);
        set_count.update(|c| *c += 1);
    });
    let handle_reset = Callback::new(move |_: ()| {
        set_count.set(0);
    });

    view! {
        <div>
            <p class="text-slate-700">
                "Last color: " {last_color} " — fired " {count} " times"
            </p>
            <div class="mt-2 flex gap-2">
                <ColorButton on_pick=handle_pick />
                <ResetButton on_reset=handle_reset />
            </div>
        </div>
    }
}
