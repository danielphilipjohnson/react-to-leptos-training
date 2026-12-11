use leptos::prelude::*;

#[component]
pub fn SortToggle() -> impl IntoView {
  let (nums, set_nums) = signal(vec![4, 1, 7, 3]);
  let (asc, set_asc) = signal(true);

  let sorted = move || {
    let mut n = nums.get();
    n.sort_by(|a, b| if asc { a.cmp(b) } else { b.cmp(a) });
    n
  };

  view! {
    <div>
      <button
        class="rounded bg-slate-900 px-3 py-1.5 text-white"
        on:click=move |_| set_asc.set(!asc.get())
      >
        Sort { asc.get() || "descending" } { !asc.get() && "ascending" }
      </button>
      <p class="mt-2 text-slate-700">
        { sorted().join(", ") }
      </p>
    </div>
  }
}