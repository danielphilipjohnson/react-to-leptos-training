use leptos::prelude::*;

fn use_counter(initial: i32) -> (ReadSignal<i32>, Callback<()>, Callback<()>) {
    let (count, set_count) = signal(initial);
    let increment = Callback::new(move |_: ()| set_count.update(|c| *c += 1));
    let decrement = Callback::new(move |_: ()| set_count.update(|c| *c -= 1));
    (count, increment, decrement)
}

#[component]
fn CounterWidget(label: &'static str, initial: i32) -> impl IntoView {
    let (count, increment, decrement) = use_counter(initial);

    view! {
        <div class="flex items-center gap-2">
            <span class="text-slate-700">{label} ":"</span>
            <button class="rounded bg-slate-200 px-2 py-1"
                    on:click=move |_| decrement.run(())>
                "−"
            </button>
            <span class="w-8 text-center">{count}</span>
            <button class="rounded bg-slate-900 px-2 py-1 text-white"
                    on:click=move |_| increment.run(())>
                "+"
            </button>
        </div>
    }
}

#[component]
pub fn CustomHook() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            <CounterWidget label="Apples" initial=0 />
            <CounterWidget label="Oranges" initial=10 />
        </div>
    }
}
