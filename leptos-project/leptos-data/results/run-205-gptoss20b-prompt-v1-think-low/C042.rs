use leptos::*;

#[component]
pub fn SortToggle(cx: Scope) -> impl IntoView {
    let nums = vec![4, 1, 7, 3];
    let asc = create_signal(cx, true);

    let sorted = move || {
        let mut v = nums.clone();
        v.sort_by(|a, b| {
            if asc.get() {
                a.cmp(b)
            } else {
                b.cmp(a)
            }
        });
        v
    };

    view! { cx,
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| asc.update(|a| *a = !*a)
            >
                {move || format!("Sort {}", if asc.get() { "descending" } else { "ascending" })}
            </button>
            <p class="mt-2 text-slate-700">
                {move || sorted().join(", ")}
            </p>
        </div>
    }
}