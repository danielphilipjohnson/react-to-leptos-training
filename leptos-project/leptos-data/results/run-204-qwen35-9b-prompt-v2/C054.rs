use leptos::prelude::*;

#[component]
pub fn EffectDeps() -> impl IntoView {
  let count = signal(1);
  let last_doubled = signal(2);

  // In Leptos, we use create_effect to mimic useEffect behavior.
  // The effect runs when the dependencies change.
  create_effect(move |_| {
    let current_count = *count.get();
    set_last_doubled(current_count * 2);
  });

  view! {
    <div>
      <button
        class="rounded bg-slate-900 px-3 py-1.5 text-white"
        on:click=move |_| {
          let new_count = count.get() + 1;
          set_count(new_count);
        }
      >
        <span>Count: </span>
        <span>{count}</span>
      </button>
      <p class="mt-2 text-slate-700">
        <span>Last doubled: </span>
        <span>{last_doubled}</span>
      </p>
    </div>
  }
}