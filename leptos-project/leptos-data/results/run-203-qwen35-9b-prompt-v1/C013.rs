use_signal!;

#[component]
fn IncrementButton(
    props: IncrementButtonProps,
) -> impl IntoView {
    let click = use_action(move || props.onClick);

    view! {
        <button
            class="rounded bg-slate-900 px-3 py-1.5 text-white"
            on:click=move |_| click()
        >
            "Increment"
        </button>
    }
}

#[derive(Props)]
struct IncrementButtonProps {
    #[prop(into)]
    onClick: Fn<(), OutputValue = ()>,
}

#[component]
fn Parent() -> impl IntoView {
    let count = use_signal(|| 0);

    view! {
        <div>
            <p class="text-slate-700">Count: {count}</p>
            <IncrementButton onClick=move |_| count.update(|c| *c += 1) />
        </div>
    }
}