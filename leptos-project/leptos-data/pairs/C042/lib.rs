use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = vec![4i32, 1, 7, 3];
    let (asc, set_asc) = signal(true);
    let sorted = Memo::new(move |_| {
        let mut v = nums.clone();
        v.sort();
        if !asc.get() { v.reverse(); }
        v
    });

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)>
                {move || if asc.get() { "Sort descending" } else { "Sort ascending" }}
            </button>
            <p class="mt-2 text-slate-700">
                {move || sorted.get().iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")}
            </p>
        </div>
    }
}
