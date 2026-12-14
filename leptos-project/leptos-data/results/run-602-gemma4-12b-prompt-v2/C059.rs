use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2, 4]);
    let (text, set_text) = signal(String::new());

    let add = move |_| {
        let n = text.parse::<i32>();
        if n.is_ok() {
            set_nums.update(|v| v.push(n.unwrap()));
        }
        set_text(String::new());
    };

    let sum = move || {
        nums.read().iter().map(|&x| x as i32).sum::<i32>()
    };

    let count = move || nums.read().len();

    let avg = move || {
        let len = count();
        let s = sum();
        if len > 0 {
            format!("{:.1}", s as f64 / len as f64)
        } else {
            "0".to_string()
        }
    };

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                on:input=move |ev| {
                    set_text(event_target_value(&ev));
                }
            />
            <button
                class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=add
            >
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                "n=" {count} " sum=" {sum} " avg=" {avg}
            </p>
        </div>
    }
}