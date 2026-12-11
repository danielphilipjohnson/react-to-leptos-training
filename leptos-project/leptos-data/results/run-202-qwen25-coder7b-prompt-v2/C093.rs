use leptos::prelude::*;

#[component]
pub fn Wizard() -> impl IntoView {
  let (step, set_step) = signal(0);
  let (email, set_email) = signal("");
  let (name, set_name) = signal("");

  let email_ok = move || email.get().contains('@') && email.get().contains('.');
  let name_ok = move || name.get().trim().len() >= 2;

  view! {
    <div>
      {if step.get() == 0 {
        view! {
          <div>
            <input
              type="email"
              class="rounded border border-slate-300 px-3 py-1.5"
              placeholder="Email"
              value=email.get()
              on:input=move |ev| set_email.set(ev.target_value())
            />
            <button
              class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              disabled=!email_ok()
              on:click=move |_| set_step.set(1)
            >
              Next
            </button>
          </div>
        }
      } else if step.get() == 1 {
        view! {
          <div>
            <input
              class="rounded border border-slate-300 px-3 py-1.5"
              placeholder="Name"
              value=name.get()
              on:input=move |ev| set_name.set(ev.target_value())
            />
            <button
              class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              disabled=!name_ok()
              on:click=move |_| set_step.set(2)
            >
              Next
            </button>
          </div>
        }
      } else if step.get() == 2 {
        view! {
          <div>
            <p class="text-slate-700">Done: {name.get()} ({email.get()})</p>
            <button class="mt-2 rounded bg-slate-200 px-3 py-1.5" on:click=move |_| set_step.set(0)>
              Restart
            </button>
          </div>
        }
      }}
    </div>
  }
}