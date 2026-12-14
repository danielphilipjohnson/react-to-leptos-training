use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2, 4]);
    let (text, set_text) = signal(String::new());

    let add = move |_| {
        let n = text.get().parse::<i32>().unwrap_or(0);
        if n != 0 || text.get().parse::<i32>().is_ok() {
            set_nums.update(|v| v.push(n));
        }
        set_text.set(String::new());
    };

    let sum = move || {
        nums.get().iter().sum::<i32>()
    };

    let avg = move || {
        let current_nums = nums.get();
        let current_sum = sum();
        if current_nums.is_empty() {
            "0".to_string()
        } else {
            format!("{:.1}", current_sum as f64 / current_nums.len() as f64)
        }
    };

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                prop:value=move || text.get()
                on:input=move |ev| set_text.set(event_target_value(&ev))
            />
            <button
                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=add
            >
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("n={} sum={} avg={}", nums.get().len(), sum(), avg())}
            </p>
        </div>
    }
}