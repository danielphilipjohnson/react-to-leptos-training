use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = vec![4, 1, 7, 3];
    let (asc, set_asc) = signal(true);

    let sorted = move || {
        let mut nums_clone = nums.clone();
        nums_clone.sort_by(|a, b| if asc.get() { a.cmp(b) } else { b.cmp(a) });
        nums_clone
    };

    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_asc.update(|a| *a = !*a)
            >
                Sort {if asc.get() { "descending" } else { "ascending" }}
            </button>
            <p class="mt-2 text-slate-700">{sorted().join(", ")}</p>
        </div>
    }
}