use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2i32, 4i32]);
    let (text, set_text) = signal(String::new());

    let sum = Memo::new(move |_| nums.get().iter().copied().sum::<i32>());

    let avg = Memo::new(move |_| {
        let n = nums.get().len();
        if n == 0 {
            "0".to_string()
        } else {
            let s = sum.get();
            format!("{:.1}", s as f64 / n as f64)
        }
    });

    view! {
        <div>
            <input class="w-24 rounded border border-slate-300 px-3 py-1.5"
                   placeholder="number"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| {
                        let n = text.get().trim().parse::<i32>();
                        if let Ok(v) = n {
                            set_nums.update(|list| list.push(v));
                        }
                        set_text.set(String::new());
                    }>
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("n={} sum={} avg={}", nums.get().len(), sum.get(), avg.get())}
            </p>
        </div>
    }
}