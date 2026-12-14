use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = vec![4, 1, 7, 3];
    let (asc, set_asc) = signal(true);

    let sorted = move || {
        let mut v = nums.clone();
        v.sort_by(|a, b| {
            if asc() {
                a.cmp(b)
            } else {
                b.cmp(a)
            }
        });
        v
    };

    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_asc.update(|a| *a = !*a)
            >
                {move || format!("Sort {}", if asc() { "descending" } else { "ascending" })}
            </button>
            <p class="mt-2 text-slate-700">
                {move || sorted().join(", ")}
            </p>
        </div>
    }
}