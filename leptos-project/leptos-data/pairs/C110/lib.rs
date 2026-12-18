use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct Todo {
    id: u32,
    text: String,
    done: bool,
}

#[component]
pub fn AsyncTodoFetch() -> impl IntoView {
    let (todos, set_todos) = signal(Vec::<Todo>::new());
    let (text, set_text) = signal(String::new());
    let (next_id, set_next_id) = signal(1u32);
    let (retry_count, set_retry_count) = signal(0u32);

    let fetched = AsyncDerived::new_unsync(move || {
        let _ = retry_count.get();
        async move {
            vec![
                Todo { id: 0, text: "Buy milk".to_string(), done: false },
                Todo { id: 1, text: "Walk dog".to_string(), done: true },
            ]
        }
    });

    Effect::new(move |_| {
        if let Some(data) = fetched.get() {
            set_todos.set(data);
        }
    });

    let loading = Memo::new(move |_| fetched.get().is_none());

    let add = move || {
        let trimmed = text.get().trim().to_string();
        if trimmed.is_empty() { return; }
        let id = next_id.get();
        set_next_id.update(|n| *n += 1);
        set_todos.update(|v| v.push(Todo { id, text: trimmed, done: false }));
        set_text.set(String::new());
    };

    view! {
        <div>
            <Show when=move || loading.get()
                  fallback=move || view! {
                      <div>
                          <div>
                              <input class="rounded border border-slate-300 px-3 py-1.5"
                                     placeholder="New todo"
                                     prop:value=move || text.get()
                                     on:input=move |ev| set_text.set(event_target_value(&ev))
                                     on:keydown=move |ev| {
                                         if ev.key() == "Enter" { add(); }
                                     } />
                              <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                      on:click=move |_| add()>
                                  "Add"
                              </button>
                          </div>
                          <ul class="mt-2 list-none pl-0">
                              <For each=move || todos.get()
                                   key=|t| t.id
                                   children=move |t| view! {
                                       <li class="flex items-center gap-2">
                                           <input type="checkbox"
                                                  prop:checked=move || t.done
                                                  on:change=move |_| set_todos.update(|v| {
                                                      for item in v.iter_mut() {
                                                          if item.id == t.id { item.done = !item.done; }
                                                      }
                                                  }) />
                                           <span class=move || if t.done { "line-through text-slate-400" } else { "text-slate-700" }>
                                               {t.text.clone()}
                                           </span>
                                       </li>
                                   } />
                          </ul>
                      </div>
                  }>
                <p class="text-slate-500">"Loading todos..."</p>
            </Show>
        </div>
    }
}
