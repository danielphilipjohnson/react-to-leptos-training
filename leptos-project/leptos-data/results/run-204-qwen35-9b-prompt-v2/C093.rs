use leptos::prelude::*;

#[component]
pub fn Wizard() -> impl IntoView {
  let (step, set_step) = signal(0);
  let (email, set_email) = signal(String::new());
  let (name, set_name) = signal(String::new());

  let email_ok = move || {
    email()
      .contains("@")
      && email()
      .contains(".")
  };

  let name_ok = move || {
    name().trim().len() >= 2
  };

  view! {
    <div>
      {move || match step() {
        0 => view! {
          <div>
            <input
              type="email"
              class="rounded border border-slate-300 px-3 py-1.5"
              placeholder="Email"
              value=email
              on:input={move |e| set_email(e.value)}
            />
            <button
              class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              disabled={!email_ok()}
              on:click=move |_| {
                set_step(1);
              }
            >
              "Next"
            </button>
          </div>
        },
        1 => view! {
          <div>
            <input
              class="rounded border border-slate-300 px-3 py-1.5"
              placeholder="Name"
              value=name
              on:input={move |e| set_name(e.value)}
            />
            <button
              class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
              disabled={!name_ok()}
              on:click=move |_| {
                set_step(2);
              }
            >
              "Next"
            </button>
          </div>
        },
        2 => view! {
          <div>
            <p class="text-slate-700">
              "Done: "
              {name}
              " ("
              {email}
              ")"
            </p>
            <button
              class="mt-2 rounded bg-slate-200 px-3 py-1.5"
              on:click=move |_| {
                set_step(0);
              }
            >
              "Restart"
            </button>
          </div>
        },
        _ => view! {}
      }}
    </div>
  }
}