use leptos::prelude::*;

#[component]
pub fn TwoColumnMove() -> impl IntoView {
    let (cards, set_cards) = signal(vec![
        (0u32, "Task 1".to_string(), "todo".to_string()),
        (1u32, "Task 2".to_string(), "todo".to_string()),
        (2u32, "Done 1".to_string(), "done".to_string()),
    ]);
    let cols: Vec<(String, Vec<(u32, String, String)>)> = vec!["todo", "done"]
        .into_iter()
        .map(|c| (c.to_string(), Vec::new()))
        .collect();

    let cols = Memo::new(move |_| {
        cols
            .iter()
            .map(|(col, _)| {
                (
                    col.clone(),
                    cards
                        .get()
                        .into_iter()
                        .filter(|c| c.2 == *col)
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    });

    view! {
        <div class="flex gap-4">
            <For each=move || cols.get()
                 key=|c| c.0.clone()
                 children=move |(col, col_cards)| view! {
                     <div class="w-40 rounded bg-slate-100 p-2">
                         <p class="font-semibold capitalize">{col.clone()}</p>
                         <For each=move || col_cards.clone()
                              key=|c| c.0
                              children=move |(id, title, c)| view! {
                                  <div class="mt-1 rounded bg-white p-2 text-sm">
                                      {title}
                                      <button class="ml-1 text-xs text-slate-500 underline"
                                              on:click=move |_| {
                                                  let next = if c == "todo" { "done" } else { "todo" };
                                                  set_cards.update(|v| {
                                                      for x in v.iter_mut() {
                                                          if x.0 == id { x.2 = next.to_string(); }
                                                      }
                                                  });
                                              }>
                                          "move"
                                      </button>
                                  </div>
                              } />
                     </div>
                 } />
        </div>
    }
}
