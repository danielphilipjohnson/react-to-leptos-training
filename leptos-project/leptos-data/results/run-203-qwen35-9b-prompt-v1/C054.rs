use_effective_pathname!();

#[component]
pub fn EffectDeps() -> impl IntoView {
    let count = create_signal(1);
    let last_doubled = create_signal(2);

    use_effect(move || {
        let prev_count = count.get();
        let new_last_doubled = prev_count * 2;
        last_doubled.set(new_last_doubled);
    }, [count]);

    view! {
        div {
            button {
                class: "rounded bg-slate-900 px-3 py-1.5 text-white",
                on:click => move |_| count.update(|c| *c += 1),
                children = { "Count: " } + count.get()
            }
            p {
                class: "mt-2 text-slate-700",
                children = { "Last doubled: " } + last_doubled.get()
            }
        }
    }
}