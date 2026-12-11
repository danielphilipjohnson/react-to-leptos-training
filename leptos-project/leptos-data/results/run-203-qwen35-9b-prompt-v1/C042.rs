use::{create_signal, create_memo};

#[component]
pub fn SortToggle() -> impl IntoView {
    let nums = create_signal(vec![4, 1, 7, 3]);
    let asc = create_signal(true);

    let sorted = create_memo(move |_| {
        let n = nums.get();
        let a = asc.get();
        let mut s = n.clone();
        s.sort_by(|a, b| if a { a.cmp(b) } else { b.cmp(a) });
        s
    });

    view! {
        div class="flex flex-col gap-2 items-center justify-center p-4 bg-white rounded-lg shadow-sm border border-slate-200",
            button class="rounded bg-slate-900 px-3 py-1.5 text-white hover:bg-slate-800 transition-colors cursor-pointer",
            on:click = move |_| asc.set(!asc.get()),
            "Sort {if asc.get() { \"descending\" } else { \"ascending\" }}"
        div class="mt-2 text-slate-700 font-medium",
        sorted.map(|s| s.join(", "))
    }
}