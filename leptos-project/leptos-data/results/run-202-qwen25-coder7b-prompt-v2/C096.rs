use leptos::prelude::*;

#[component]
pub fn MiniTodo() -> impl IntoView {
  let (todos, set_todos) = signal(Vec::<Todo>::new());
  let (text, set_text) = signal(String::new());
  let (filter, set_filter) = signal("all");

  let add = move || {
    let t = text.get().trim();
    if !t.is_empty() {
      set_todos.update(|ts| {
        ts.push(Todo {
          id: next_id.get(),
          text: t.to_string(),
          done: false,
        });
      });
      set_text.set(String::new());
      next_id.update(|id| id + 1);
    }
  };

  let visible = todos.get().iter().filter(|t| {
    match filter.get().as_str() {
      "all" => true,
      "done" => t.done,
      "active" => !t.done,
      _ => unreachable!(),
    }
  });

  view! {
    <div>
      <div class="flex gap-2">
        <input
          class="rounded border border-slate-300 px-3 py-1.5"
          placeholder="New todo"
          value=text.get()
          on:input=move |ev| set_text.set(event_target_value(&ev))
        />
        <button class="rounded bg-slate-900 px-3 py-1.5 text-white" on:click=add>
          Add
        </button>
      </div>
      <div class="mt-2 flex gap-2">
        {(["all", "active", "done"] as Vec<&str>).map(|f| {
          view! {
            <button
              key=f
              class=if f == filter.get() { "font-semibold text-slate-900 underline" } else { "text-slate-500" }
              on:click=move |_| set_filter.set(f)
            >
              {f}
            </button>
          }
        })}
      </div>
      <ul class="mt-2 list-disc pl-5">
        {visible.map(|t| {
          view! {
            <li key=t.id>
              <label class="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked=t.done
                  on:change=move |_| set_todos.update(|ts| {
                    let index = ts.iter().position(|x| x.id == t.id).unwrap();
                    ts[index].done = !ts[index].done;
                  })
                />
                <span class=if t.done { "line-through text-slate-400" } else { "text-slate-700" }>{t.text}</span>
                <button
                  class="ml-2 text-red-600"
                  on:click=move |_| set_todos.update(|ts| {
                    let index = ts.iter().position(|x| x.id == t.id).unwrap();
                    ts.remove(index);
                  })
                >
                  x
                </button>
              </label>
            </li>
          }
        })}
      </ul>
    </div>
  }
}

#[derive(Clone)]
struct Todo {
  id: u32,
  text: String,
  done: bool,
}

static next_id: AtomicU32 = AtomicU32::new(0);