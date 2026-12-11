use leptos::prelude::*;

type Item = { id: Number; text: String };

#[component]
pub fn EditableList() -> impl IntoView {
  let (items, set_items) = create_signal(vec![
    Item { id: 0, text: "Alpha".to_string() },
    Item { id: 1, text: "Beta".to_string() },
  ]);

  let (editing, set_editing) = create_signal::<Option<Number>>(None);
  let (draft, set_draft) = create_signal("");

  let save = move |_| {
    let id = editing.get();
    if let Some(id) = id {
      let new_items = items.read().clone().into_iter().map(|x| {
        if x.id == id {
          Item { text: draft.read().clone(), ..x }
        } else {
          x
        }
      }).collect();
      set_items.write(new_items);
    }
    set_editing.set(None);
  };

  let edit = move |_| {
    let id = items.read().iter().find(|it| it.id == *editing.get()).map(|it| it.id).unwrap_or_default();
    set_editing.set(Some(id));
    if let Some(item) = items.read().iter().find(|it| it.id == id) {
      set_draft.write(item.text.clone());
    }
  };

  view! {
    <ul class="list-disc pl-5">
      {move || items.read().clone().into_iter().map(move |it| {
        let is_editing = editing.get() == Some(it.id);
        view! {
          <li key={it.id}>
            {if is_editing {
              view! {
                <span>
                  <input
                    class="rounded border border-slate-300 px-2 py-1"
                    value={draft.read().clone()}
                    on:change=move |e| set_draft.write(e.value())
                  />
                  <button class="ml-2 text-green-700" on:click=save>
                    "Save"
                  </button>
                </span>
              }
            } else {
              view! {
                <span>
                  {it.text}
                  <button
                    class="ml-2 text-slate-500 underline"
                    on:click=move |_| edit()
                  >
                    "Edit"
                  </button>
                </span>
              }
            }}
          </li>
        }
      })}
    </ul>
  }
}