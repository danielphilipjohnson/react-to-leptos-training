use leptos::*;

#[component]
pub fn EffectDeps(cx: Scope) -> impl IntoView {
    let (count, set_count) = create_signal(cx, 1);
    let (last_doubled, set_last_doubled) = create_signal(cx, 2);

    create_effect(cx, move |_| {
        set_last_doubled(count() * 2);
    });

    view! { cx,
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_count.update(|c| *c += 1)
            >
                {move || format!("Count: {}", count())}
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("Last doubled: {}", last_doubled())}
            </p>
        </div>
    }
}