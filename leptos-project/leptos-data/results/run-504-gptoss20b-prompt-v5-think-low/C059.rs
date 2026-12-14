use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2i32, 4i32]);
    let (text, set_text) = signal(String::new());

    let sum = Memo::new(move |_| nums.get().iter().sum::<i32>());

    let avg = move || {
        let len = nums.get().len();
        if len > 0 {
            format!("{:.1}", sum.get() as f64 / len as f64)
        } else {
            "0".to_string()
        }
    };

    let set_nums = set_nums.clone();
    let set_text = set_text.clone();
    let text = text.clone();
    let add = move || {
        let n = text.get().parse::<i32>().ok();
        if let Some(n) = n {
            set_nums.update(|v| v.push(n));
        }
        set_text.set(String::new());
    };

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                value=move || text.get()
                on:input=move |ev| set_text.set(event_target_value(&ev))
            />
            <button
                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| add()
            >
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("n={} sum={} avg={}", nums.get().len(), sum.get(), avg())}
            </p>
        </div>
    }
}