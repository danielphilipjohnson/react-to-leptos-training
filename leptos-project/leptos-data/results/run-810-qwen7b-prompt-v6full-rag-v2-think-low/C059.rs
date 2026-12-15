use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2, 4]);
    let (text, set_text) = signal(String::new());

    let add = move || {
        let n = text.get().parse::<i32>().ok().unwrap_or(0);
        set_nums.update(|v| v.push(n));
        set_text.set(String::new());
    };

    let sum = move || nums.get().iter().sum::<i32>();

    view! {
        <div>
            <input
                class="w-24 rounded border border-slate-300 px-3 py-1.5"
                placeholder="number"
                prop:value=move || text.get()
                on:input=move |ev| set_text.set(event_target_value(&ev))
            />
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white" on:click=move |_| add()>
                "Add"
            </button>
            <p class="mt-2 text-slate-700">
                {move || format!("n={}", nums.get().len())}
                " sum={}"
                {move || sum().to_string()}
                " avg={}"
                {move || if nums.get().len() > 0 { format!("{:.1}", sum().get() as f32 / nums.get().len() as f32) } else { "0".to_string() }}
            </p>
        </div>
    }
}