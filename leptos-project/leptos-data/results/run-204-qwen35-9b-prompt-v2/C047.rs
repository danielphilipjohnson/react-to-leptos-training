use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
  let (step, set_step) = signal(0);
  let (name, set_name) = signal(String::new());

  view! {
    <div>
      {move || match *step.get() {
        0 => view! {
          <div>
            <input
              class="rounded border border-slate-300 px-3 py-1.5"
              placeholder="Name"
              value=move || name.get().to_string()
              on:input={move |e| set_name(e.value)}
            />
            <button
              class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              disabled=move || name.get().is_empty()
              on:click={move |_| {
                set_step(1);
              }}
            >
              "Next"
            </button>
          </div>
        },
        1 => view! {
          <div>
            <p class="text-slate-700">format!("Hello, {}!", name.get())</p>
            <button class="mt-2 rounded bg-slate-200 px-3 py-1.5" on:click={move |_| set_step(0)}>
              "Back"
            </button>
          </div>
        },
        _ => view! {},
      }}
    </div>
  }
}