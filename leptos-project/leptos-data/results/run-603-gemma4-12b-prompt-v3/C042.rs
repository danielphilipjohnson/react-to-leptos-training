use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = vec![4, 1, 7, 3];
    let (asc, set_asc) = signal(true);

    let sorted = Memo::new(move |_| {
        let mut list = nums.clone();
        list.sort_by(|a, b| {
            if asc.get() {
                a.cmp(b)
            } else {
                b.cmp(a)
            }
        });
        list
    });

    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_asc.update(|a| *a = !*a)
            >
                "Sort " {move || if asc.get() { "descending" } else { "ascending" }}
            </button>
            <p class="mt-2 text-slate-700">
                {move || sorted.get().iter().map(|n| n.to_string()).collect::<Vec<String>>().join(", ")}
            </p>
        </div>
    }
}