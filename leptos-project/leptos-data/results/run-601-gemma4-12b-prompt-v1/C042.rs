```rust
use leptos::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = use_memo(|_| vec![4, 1, 7, 3]);
    let (asc, set_asc) = create_signal(true);

    let sorted = use_memo(move |_| {
        let mut list = nums.get().clone();
        if asc.get() {
            list.sort();
        } else {
            list.sort_by(|a, b| b.cmp(a));
        }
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
                {move || sorted.get().iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")}
            </p>
        </div>
    }
}
```