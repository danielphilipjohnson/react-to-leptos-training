use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
  let (query, set_query) = create_signal("");
  let (state, set_state) = create_signal({
    loading: false,
    results: vec![],
  });

  on_cleanup(move || {
    // Cleanup logic if needed
  });

  on_change(query, move |_| {
    let query_value = query.get();
    if query_value.is_empty() {
      set_state.set({
        loading: false,
        results: vec![],
      });
      return;
    }
    let cancelled = Rc::new(Cell::new(false));
    set_state.set({
      loading: true,
      results: vec![],
    });
    let cancelled_clone = cancelled.clone();
    spawn_local(async move {
      if cancelled_clone.get() {
        return;
      }
      let response = fetch(format!("/api/search?q={}", query_value))
        .await
        .unwrap();
      let data: Vec<String> = response.json().await.unwrap();
      if !cancelled_clone.get() {
        set_state.set({
          loading: false,
          results: data,
        });
      }
    });
  });

  view! {
    <div>
      <input
        class="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search..."
        value=query.get()
        on:input=move |ev| {
          set_query.set(event_target_value(&ev));
        }
      />
      {move || if state.get().loading {
        view! { <p class="mt-2 text-slate-500">"Searching..."</p> }
      } else if state.get().results.is_empty() && !query.get().is_empty() {
        view! { <p class="mt-2 text-slate-500">"No results"</p> }
      } else {
        view! { <ul class="mt-2 list-disc pl-5 text-slate-700">
          {move || state.get().results.iter().map(|r| view! { <li key=r>{r}</li> }).collect()}
        </ul> }
      }}
    </div>
  }
}