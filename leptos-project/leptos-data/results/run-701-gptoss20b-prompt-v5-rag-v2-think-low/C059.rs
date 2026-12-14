use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2i32, 4i32]);
    let (text, set_text) = signal(String::new());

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
                {move || {
                    let list = nums.get();
                    let len = list.len();
                    let sum: i32 = list.iter().sum();
                    let avg = if len > 0 {
                        format!("{:.1}", sum as f64 / len as f64)
                    } else {
                        "0".to_string()
                    };
                    format!("n={} sum={} avg={}", len, sum, avg)
                }}
            </p>
        </div>
    }
}