use leptos::prelude::*;

#[derive(Clone, Copy)]
enum Action {
    Increment,
    Decrement,
    Reset,
}

fn reducer(state: i32, action: Action) -> i32 {
    match action {
        Action::Increment => state + 1,
        Action::Decrement => state - 1,
        Action::Reset => 0,
    }
}

#[component]
pub fn ReducerCounter() -> impl IntoView {
    let (count, set_count) = signal(0i32);

    view! {
        <div class="flex items-center gap-2">
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    on:click=move |_| set_count.update(|c| *c = reducer(*c, Action::Decrement))>
                "−"
            </button>
            <span class="w-8 text-center font-mono">{count}</span>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_count.update(|c| *c = reducer(*c, Action::Increment))>
                "+"
            </button>
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    on:click=move |_| set_count.update(|c| *c = reducer(*c, Action::Reset))>
                "Reset"
            </button>
        </div>
    }
}
