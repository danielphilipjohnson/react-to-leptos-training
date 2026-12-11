use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
  let (nums, set_nums) = signal(vec![2, 4]);
  let (text, set_text) = signal(String::new());

  let add = move || {
    if let Ok(n) = text.to_string().parse::<i32>() {
      let mut new_nums = nums.get_untracked();
      new_nums.push(n);
      set_nums.set(new_nums);
    }
    set_text.set(String::new());
  };

  let sum: i32 = nums.get_untracked().iter().sum();
  let avg = if !nums.get_untracked().is_empty() {
    (sum as f64 / nums.get_untracked().len() as f64).to_string()
  } else {
    String::from("0")
  };

  view! {
    <div>
      <input
        class="w-24 rounded border border-slate-300 px-3 py-1.5"
        placeholder="number"
        value={text}
        on:input={(e) => set_text.set(e.value())}
      />
      <button
        class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        on:click=move |_| add()
      >
        "Add"
      </button>
      <p class="mt-2 text-slate-700">
        n={nums.get().len()} sum={sum} avg={avg}
      </p>
    </div>
  }
}