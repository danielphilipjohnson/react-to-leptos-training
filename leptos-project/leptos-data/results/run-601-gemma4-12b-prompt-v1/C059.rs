```rust
use leptos::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = create_signal(vec![2, 4]);
    let (text, set_text) = create_signal(String::new());

    let add = move |_| {
        let current_text = text.get();
        if let Ok(n) = current_text.parse::<i32>() {
            set_nums.update(|v| v.push(n));
        }
        set_text.set(String::new());
    };

    let sum = move || {
        nums.get().iter().sum::<i32>()
    };

    let avg = move || {
        let n_list = nums.get();
        let len = n_list.len();
        if len > 0 {
            format!("{:.1}", sum() as f64 / len as f64)
        } else {
            "0".to_string()
        }
    };

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                r#type="text"
                prop:value=text
                on:input=move |ev| {
                    set_text.set(event_target_value(&ev));
                }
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
```