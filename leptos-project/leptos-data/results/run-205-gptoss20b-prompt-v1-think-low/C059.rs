use leptos::*;

#[component]
pub fn StatsBar(cx: Scope) -> impl IntoView {
    let (nums, set_nums) = create_signal(cx, vec![2, 4]);
    let (text, set_text) = create_signal(cx, String::new());

    let add = move |_| {
        if let Ok(n) = text().trim().parse::<i32>() {
            set_nums(|v| {
                let mut new = v.clone();
                new.push(n);
                new
            });
        }
        set_text(String::new());
    };

    let sum = move || nums().iter().sum::<i32>();

    view! { cx,
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                value={text}
                on_input=move |ev| set_text(event_target_value(&ev))
            />
            <button
                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on_click=add
            >
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("n={} sum={} avg={}", nums().len(), sum(), if nums().is_empty() { "0".to_string() } else { (sum() as f64 / nums().len() as f64).to_string() })}
            </p>
        </div>
    }
}