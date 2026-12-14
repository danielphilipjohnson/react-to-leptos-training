use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = vec![4, 1, 7, 3];
    let (asc, set_asc) = signal(true);

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_asc.update(|a| *a = !*a)>
                {move || format!("Sort {}", if asc.get() { "descending" } else { "ascending" })}
            </button>
            <p class="mt-2 text-slate-700">
                {move || {
                    let mut sorted = nums.clone();
                    sorted.sort_by(|a, b| {
                        if asc.get() {
                            a.cmp(b)
                        } else {
                            b.cmp(a)
                        }
                    });
                    sorted.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")
                }}
            </p>
        </div>
    }
}