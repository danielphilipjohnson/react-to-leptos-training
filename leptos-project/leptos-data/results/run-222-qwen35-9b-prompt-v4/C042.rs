use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let (nums, set_nums) = signal(vec![4, 1, 7, 3]);
    let (asc, set_asc) = signal(true);

    let sorted = move || {
        let mut n = nums.get().clone();
        n.sort(|a, b| if asc { a - b } else { b - a });
        n
    };

    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_asc.update(|a| *a = !a)
            >
                Sort {asc} & {" "} {if asc { "descending" } else { "ascending" }}
            </button>
            <p class="mt-2 text-slate-700">{sorted().join(", ")}</p>
        </div>
    }
}