use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2, 4]);
    let (text, set_text) = signal(String::new());

    let add = move |_| {
        if let Ok(n) = text().trim().parse::<i32>() {
            set_nums.update(|v| v.push(n));
        }
        set_text.set(String::new());
    };

    let sum = nums().iter().sum::<i32>();
    let avg = if !nums().is_empty() {
        format!("{:.1}", sum as f64 / nums().len() as f64)
    } else {
        "0".to_string()
    };

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                value=text()
                on_input=move |ev| set_text.set(event_target_value(&ev))
            />
            <button
                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on_click=add
            >
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {format!("n={} sum={} avg={}", nums().len(), sum, avg)}
            </p>
        </div>
    }
}