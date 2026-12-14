use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2i32, 4i32]);
    let (text, set_text) = signal(String::new());

    let set_nums_clone = set_nums.clone();
    let set_text_clone = set_text.clone();
    let add = move || {
        let n = text.get().trim().parse::<i32>().ok();
        if let Some(v) = n {
            set_nums_clone.update(|v| v.push(v));
        }
        set_text_clone.set(String::new());
    };

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                value={text}
                on:input=move |ev| set_text.set(event_target_value(&ev))
            />
            <button
                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| add()
            >
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || {
                    let nums_vec = nums.get();
                    let sum: i32 = nums_vec.iter().sum();
                    let avg = if !nums_vec.is_empty() {
                        format!("{:.1}", sum as f64 / nums_vec.len() as f64)
                    } else {
                        "0".to_string()
                    };
                    format!("n={} sum={} avg={}", nums_vec.len(), sum, avg)
                }}
            </p>
        </div>
    }
}