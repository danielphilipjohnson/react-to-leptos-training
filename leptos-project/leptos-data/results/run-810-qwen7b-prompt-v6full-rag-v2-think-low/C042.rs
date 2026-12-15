use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let (nums, set_nums) = signal(vec![4, 1, 7, 3]);
    let (asc, set_asc) = signal(true);

    let sorted = Memo::new(move |_| {
        let nums_clone = nums.get();
        let asc_clone = asc.get();
        let mut nums_sorted = nums_clone.clone();
        nums_sorted.sort_by(|a, b| if asc_clone { a.cmp(b) } else { b.cmp(a) });
        nums_sorted
    });

    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_asc.update(|a| *a = !*a)
            >
                Sort {move || if asc.get() { "descending" } else { "ascending" }}
            </button>
            <p class="mt-2 text-slate-700">{move || sorted.get().join(", ")}</p>
        </div>
    }
}