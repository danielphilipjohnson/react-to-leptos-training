use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
  let (todos, set_todos) = signal(vec![]);
  let (text, set_text) = signal(String::new());
  let (filter, set_filter) = signal("all");
  let next_id = readable_signal(0);

  let add = move || {
    let t = text.get().trim();
    if !t.is_empty() {
      let id = next_id.get();
      let new_todo = Todo {
        id,
        text: t.to_string(),
        done: false,
      };
      set_todos(move |ts| ts.push(new_todo));
      set_text(String::new());
    }
  };

  let visible = move || {
    todos.get().iter().filter(|t| {
      match filter.get() {
        "all" => true,
        "done" => t.done,
        _ => !t.done,
      }
    })
    .collect::<Vec<_>>()
  };

  view! {
    <div>
      <div class="flex gap-2">
        <input
          class="rounded border border-slate-300 px-3 py-1.5"
          placeholder="New todo"
          value=text.get()
          on:input={move |e| set_text(e.value)}
        />
        <button
          class="rounded bg-slate-900 px-3 py-1.5 text-white"
          on:click=move |_| add()
        >
          "Add"
        </button>
      </div>
      <div class="mt-2 flex gap-2">
        {["all", "active", "done"].iter().map(|f| {
          let f_str = *f;
          view! {
            <button
              key=f_str
              class=move || {
                if f_str == filter.get() {
                  "font-semibold text-slate-900 underline"
                } else {
                  "text-slate-500"
                }
              }
              on:click=move |_| set_filter(f_str.to_string())
            >
              {f_str}
            </button>
          }
        })}
      </div>
      <ul class="mt-2 list-disc pl-5">
        {visible().into_iter().map(move |t| {
          let t_id = t.id;
          let t_text = t.text.clone();
          let t_done = t.done;

          view! {
            <li key=t_id>
              <label class="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked=t_done
                  on:change=move |_| {
                    set_todos(move |ts| {
                      ts.iter_mut()
                        .find(|x| x.id == t_id)
                        .map(|mut x| x.done = !t_done)
                        .is_some();
                      ts.clone()
                    })
                  }
                />
                <span class=move || {
                  if t_done {
                    "line-through text-slate-400"
                  } else {
                    "text-slate-700"
                  }
                }>
                  {t_text}
                </span>
                <button
                  class="ml-2 text-red-600"
                  on:click=move |_| {
                    set_todos(move |ts| ts.iter().filter(|x| x.id != t_id).cloned().collect());
                  }
                >
                  "x"
                </button>
              </label>
            </li>
          }
        })}
      </ul>
    </div>
  }
}

#[derive(Clone, Debug)]
struct Todo {
  id: u32,
  text: String,
  done: bool,
}