use leptos::prelude::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
  let (query, set_query) = create_signal(String::new());
  let (asc, set_asc) = create_signal(true);

  let visible = create_memo(move || {
    let query = query.get().to_lowercase();
    let asc = asc.get();
    items
      .iter()
      .filter(|i| i.to_lowercase().contains(&query))
      .cloned()
      .collect::<Vec<_>>()
      .sort_by(|a, b| if asc { a.cmp(b) } else { b.cmp(a) });
    visible
  });

  view! {
    <div>
      <div class="flex gap-2">
        <input
          class="rounded border border-slate-300 px-3 py-1.5"
          placeholder="Filter"
          value=query.get()
          on:input=move |ev| {
            set_query.set(event_target_value(&ev));
          }
        />
        <button
          class="rounded bg-slate-900 px-3 py-1.5 text-white"
          on:click=move |_| {
            set_asc.update(|a| !*a);
          }
        >
          {move || if asc.get() { "A-Z" } else { "Z-A" }}
        </button>
      </div>
      <p class="mt-2 text-sm text-slate-500">{visible.len()} of {items.len()}</p>
      <ul class="list-disc pl-5 text-slate-700">
        {move || visible.iter().map(|i| view! { <li key=i>{i}</li> }).collect::<Vec<_>>()}
      </ul>
    </div>
  }
}

let items = vec!["Banana", "apple", "Cherry", "date"];