use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2, 4]);
    let (text, set_text) = signal(String::new());

    let add = move || {
        let t = text.get();
        if !t.is_empty() {
            let n: i32 = t.parse().unwrap_or(0);
            set_nums.update(|v| v.push(n));
            set_text.set(String::new());
        }
    };

    view! {
        <div>
            <input class="w-24 rounded border border-slate-300 px-3 py-1.5"
                   placeholder="number"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white" on:click=add>
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("n={}{sum}avg={}", nums.get().len(), if nums.get().is_empty() { "0 sum=0 avg=0".to_string() } else { format!(" sum={} avg={:.1}", nums.get().iter().sum::<i32>(), nums.get().iter().sum::<i32>() as f64 / nums.get().len() as f64) })}}
            </p>
        </div>
    }
}
