use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2, 4]);
    let (text, set_text) = signal(String::new());

    let sum = Memo::new(move |_| {
        nums.get().iter().sum::<i32>()
    });

    let avg = Memo::new(move |_| {
        let n = nums.get().len();
        if n == 0 {
            "0".to_string()
        } else {
            format!("{:.1}", sum.get() as f64 / n as f64)
        }
    });

    let add = move |_| {
        let t = text.get();
        if let Ok(n) = t.parse::<i32>() {
            set_nums.update(|v| v.push(n));
            set_text.set(String::new());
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
                {move || format!("n={} sum={} avg={}", nums.get().len(), sum.get(), avg.get())}
            </p>
        </div>
    }
}