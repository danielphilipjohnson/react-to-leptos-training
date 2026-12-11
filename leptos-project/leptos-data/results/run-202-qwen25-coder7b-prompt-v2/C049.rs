use leptos::prelude::*;

#[component]
pub fn EditableList() -> impl IntoView {
  let (items, set_items) = signal(vec![
    Item { id: 0, text: "Alpha".to_string() },
    Item { id: 1, text: "Beta".to_string() },
  ]);
  let (editing, set_editing) = signal::<Option<usize>>(None);
  let (draft, set_draft) = signal("".to_string());

  let save = move |id: usize| {
    set_items.update(|xs| {
      xs.iter_mut()
        .find(|x| x.id == id)
        .map(|x| x.text = draft.get().clone());
    });
    set_editing.set(None);
  };

  view! {
    <ul class="list-disc pl-5">
      {items.get().iter().map(|it| {
        view! {
          <li key=it.id>
            {if editing.get() == Some(it.id) {
              view! {
                <span>
                  <input
                    class="rounded border border-slate-300 px-2 py-1"
                    value=draft.get()
                    on:input=move |ev| set_draft.set(ev.target.value())
                  />
                  <button class="ml-2 text-green-700" on:click=move |_| save(it.id)>
                    Save
                  </button>
                </span>
              }
            } else {
              view! {
                <span>
                  {&it.text}
                  <button class="ml-2 text-slate-500 underline" on:click=move |_| {
                    set_editing.set(Some(it.id));
                    set_draft.set(&it.text);
                  }>
                    Edit
                  </button>
                </span>
              }
            }}
          </li>
        }
      }).collect()}
    </ul>
  }
}

struct Item {
  id: usize,
  text: String,
}