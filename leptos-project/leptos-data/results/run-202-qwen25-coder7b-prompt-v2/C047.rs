use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
  let (step, set_step) = signal(0);
  let (name, set_name) = signal("");

  view! {
    <div>
      {move || if step.get() == 0 {
        view! {
          <div>
            <input
              class="rounded border border-slate-300 px-3 py-1.5"
              placeholder="Name"
              value=name.get()
              on:input=move |ev| {
                let target = event_target::<HtmlInputElement>(&ev);
                set_name.set(target.value());
              }
            />
            <button
              class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              disabled=name.get().is_empty()
              on:click=move |_| set_step.set(1)
            >
              Next
            </button>
          </div>
        }
      } else if step.get() == 1 {
        view! {
          <div>
            <p class="text-slate-700">Hello, {name.get()}!</p>
            <button class="mt-2 rounded bg-slate-200 px-3 py-1.5" on:click=move |_| set_step.set(0)>
              Back
            </button>
          </div>
        }
      } else {
        view! { <></> }
      }}
    </div>
  }
}