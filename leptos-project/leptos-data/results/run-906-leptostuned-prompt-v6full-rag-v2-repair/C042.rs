use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let (nums, set_nums) = signal(vec![4i32, 1, 7, 3]);
    let (asc, set_asc) = signal(true);

    let sorted = Memo::new(move |_| {
        let asc = asc.get();
        nums.get().clone()
            .into_iter()
            .filter(|_| true)
            .collect::<Vec<_>>()
            .sort_by(|a, b| if asc { a.cmp(b) } else { b.cmp(a) });
        nums.get().clone()
    });

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)>
                Sort {move || if asc.get() { "descending" } else { "ascending" }}
            </button>
            <p class="mt-2 text-slate-700">{move || sorted.get().join(", ")}</p>
        </div>
    }
}
```