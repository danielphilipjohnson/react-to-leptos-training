use leptos::prelude::*;

const items: Vec<String> = vec!["Banana".to_string(), "apple".to_string(), "Cherry".to_string(), "date".to_string()];

#[component]
pub fn FilterSortCount() -> impl IntoView {
  let (query, set_query) = create_signal(String::new());
  let (asc, set_asc) = create_signal(true);

  let visible = move || {
    items
      .iter()
      .filter(|i| i.to_lowercase().contains(&query.get().to_lowercase()))
      .collect::<Vec<_>>()
      .sort_by(|a, b| {
        if asc.get() {
          a.cmp(b)
        } else {
          b.cmp(a)
        }
      });
    visible.iter().map(|s| s.as_str()).collect::<Vec<_>>()
  };

  view! {
    <div>
      <div class="flex gap-2">
        <input
          class="rounded border border-slate-300 px-3 py-1.5"
          placeholder="Filter"
          value={query.get()}
          on:input=move |e| {
            let target = e.current_target.as_ref().unwrap();
            set_query.set(target.value());
          }
        />
        <button
          class="rounded bg-slate-900 px-3 py-1.5 text-white"
          on:click=move |_| {
            set_asc.update(|asc| *asc = !*asc);
          }
        >
          {if asc { "A-Z" } else { "Z-A" }}
        </button>
      </div>
      <p class="mt-2 text-sm text-slate-500">
        {visible().len()} of {items.len()}
      </p>
      <ul class="list-disc pl-5 text-slate-700">
        {for visible() |i| view! {
          <li>{i}</li>
        }}
      </ul>
    </div>
  }
}