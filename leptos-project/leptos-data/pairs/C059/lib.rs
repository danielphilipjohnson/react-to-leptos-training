use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2i64, 4]);
    let (text, set_text) = signal(String::new());
    let stats = Memo::new(move |_| {
        let v = nums.get();
        let n = v.len();
        let sum: i64 = v.iter().sum();
        (n, sum, if n > 0 { sum as f64 / n as f64 } else { 0.0 })
    });

    view! {
        <div>
            <input class="w-24 rounded border border-slate-300 px-3 py-1.5"
                   placeholder="number"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| {
                        if let Ok(n) = text.get().parse::<i64>() {
                            set_nums.update(|v| v.push(n));
                        }
                        set_text.set(String::new());
                    }>
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || {
                    let (n, sum, avg) = stats.get();
                    format!("n={} sum={} avg={:.1}", n, sum, avg)
                }}
            </p>
        </div>
    }
}
