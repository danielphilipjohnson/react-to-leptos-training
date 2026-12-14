use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = move || vec![4, 1, 7, 3];
    let (asc, set_asc) = signal(true);

    let sorted = move || {
        let mut list = nums().clone();
        if asc.get() {
            list.sort();
        } else {
            list.sort_by(|a, b| b.cmp(a));
        }
        list
    };

    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_asc.update(|a| *a = !*a)
            >
                "Sort " {move || if asc.get() { "descending" } else { "ascending" }}
            </button>
            <p class="mt-2 text-slate-700">
                {move || sorted().iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")}
            </p>
        </div>
    }
}