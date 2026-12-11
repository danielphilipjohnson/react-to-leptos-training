use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let (nums, set_nums) = signal(vec![2, 4]);
    let (text, set_text) = signal("");

    let sum = move || nums.get().iter().sum::<i32>();
    let avg = move || {
        if nums.get().is_empty() {
            "0".to_string()
        } else {
            format!("{:.1}", sum() as f64 / nums.get().len() as f64)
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
            <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white" on:click=move |_| {
                let n = event_target_value::<String>(&leptos::document::window().get_ref().unwrap().document.clone_node(false)).parse::<i32>().unwrap_or(0);
                if !n.is_nan() as bool {
                    set_nums.update(|v| v.push(n));
                    set_text.set("".to_string());
                }
            }}>
                Add
            </button>
            <p class="mt-2 text-slate-700">
                n={nums.get().len()} sum={sum()} avg={avg()}
            </p>
        </div>
    }
}