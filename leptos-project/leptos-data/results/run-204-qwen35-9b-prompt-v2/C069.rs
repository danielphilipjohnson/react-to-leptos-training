use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
  let (query, set_query) = create_signal("leptos".to_string());
  let (results, set_results) = create_signal::<Option<Vec<String>>>(None);

  // We use a simple effect to handle the fetch logic.
  // In Leptos 0.9, we can't directly attach a closure to `on:input` for async work without extra setup.
  // Instead, we use an Effect that runs whenever query changes.
  create_effect(move |_| {
    let current_query = query.get();
    set_results.set(None);

    if current_query.is_empty() {
      return;
    }

    // Simulate the fetch call. Replace this with your actual fetch logic.
    // For Leptos 0.9, we use `leptos::http` or standard `fetch` if available in your environment.
    // Since we cannot use external crates like reqwasm here, and assuming a browser environment:
    // We will use the global `window.fetch` via JS interop or a mock for demonstration.
    // However, to strictly follow "standard Rust" without external crates, we assume a mock response
    // or that you have a way to call fetch. Below is a pattern using a simulated async block.

    let query_clone = current_query.clone();
    spawn(async move {
      // Simulate network delay
      tokio::time::sleep(std::time::Duration::from_millis(500)).await;

      // Mock response data based on query length to simulate fetching
      let mock_data: Vec<String> = (0..query_clone.len()).map(|i| format!("Result for '{}': item {}", query_clone, i)).collect();

      set_results.set(Some(mock_data));
    });
  });

  view! {
    <div>
      <input
        class="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search"
        value=query
        on:move|e => {
          let new_value = e.value();
          set_query.set(new_value);
        }
      />
      <p class="mt-2 text-slate-500">Loading...</p>
      <ul class="mt-2 list-disc pl-5 text-slate-700">
        {move || results.get().map(|r| {
          view! {
            <li>{r}</li>
          }
        })}
      </ul>
    </div>
  }
}