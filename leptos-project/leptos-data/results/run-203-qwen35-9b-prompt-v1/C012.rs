use_signal!;

#[component]
pub fn DoubleCount() -> impl IntoView {
    let count = use_signal(|| 3);
    let double = move || count() * 2;

    view! {
        <div>
            <p class="text-slate-700">
                "{count()} x 2 = {double()}"
            </p>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| count.update(|c| *c += 1)
            >
                "+1"
            </button>
        </div>
    }
}