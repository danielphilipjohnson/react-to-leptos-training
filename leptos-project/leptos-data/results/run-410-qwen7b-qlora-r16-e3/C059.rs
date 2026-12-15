use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(Vec::<i32>::new());
    let (text, set_text) = signal(String::new());

    let add = move || {
        let n: i32 = text.get().parse().ok().unwrap_or(0);
        set_nums.update(|v| v.push(n));
        set_text.set(String::new());
    };

    let sum = Memo::new(move |_| nums.get().iter().sum::<i32>());

    view! {
        <div>
            <input class="w-24 rounded border border-slate-300 px-3 py-1.5"
                   placeholder="number"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| add()>
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                "n=" {nums.get().len()}
                " sum=" {sum.get()}
                " avg=" {move || if nums.get().is_empty() { "0".to_string() } else { format!("{:.1}", sum.get() as f64 / nums.get().len() as f64) } }
            </p>
        </div>
    }
}
