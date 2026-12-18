```rust
use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(Vec::new());
    let (text, set_text) = signal(String::new());

    let add = move || {
        let n = text.get().parse::<i32>();
        if let Ok(n) = n {
            set_nums.update(|v| v.push(n));
        }
        set_text.set(String::new());
    };

    let sum = move || nums.get().iter().fold(0, |acc, &n| acc + n);

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                value=text.get()
                on:input=move |ev| set_text.set(event_target_value(&ev))
            />
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white" on:click=add>
                Add
            </button>
            <p class="mt-2 text-slate-700">
                {"n="}{nums.get().len()}
                {" sum="}{sum()}
                {" avg="}{if nums.get().is_empty() { "0".to_string() } else { format!("{:.1}", sum() as f64 / nums.get().len() as f64) }}
            </p>
        </div>
    }
}
```