use leptos::prelude::*;

#[component]
pub fn SearchResults() -> impl IntoView {
  let (query, set_query) = signal(String::new());
  let (state, set_state) = create_signal({ loading: false, results: vec![] });

  effect(move || {
    let query = read(query);
    if query.is_empty() {
      set_state(|s| {
        s.loading = false;
        s.results = vec![];
      });
      return;
    }

    set_state(|s| {
      s.loading = true;
      s.results = vec![];
    });

    let query_clone = query.clone();
    async move {
      let url = format!("/api/search?q={}", query_clone);
      match fetch::<Json<Vec<String>>>(&url).await {
        Ok(response) => {
          set_state(|s| {
            s.loading = false;
            s.results = response;
          });
        }
        Err(_) => {
          set_state(|s| {
            s.loading = false;
            s.results = vec![];
          });
        }
      }
    };
  });

  view! {
    <div>
      <input
        class="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search..."
        value=move || read(query)
        on:input={move |e| {
          let target = e.target();
          set_query(move || target.value());
        }}
      />
      {read(state).loading && <p class="mt-2 text-slate-500">"Searching..."</p>}
      {!read(state).loading && read(state).results.is_empty() && !read(query).is_empty() && <p class="mt-2 text-slate-500">"No results"</p>}
      <ul class="mt-2 list-disc pl-5 text-slate-700">
        {read(state).results.iter().map(|r| {
          view! {
            <li>{r}</li>
          }
        })}
      </ul>
    </div>
  }
}