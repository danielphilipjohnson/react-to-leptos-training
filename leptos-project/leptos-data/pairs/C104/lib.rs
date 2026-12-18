use leptos::prelude::*;

#[component]
pub fn WizardStepper() -> impl IntoView {
    let (step, set_step) = signal(0usize);
    let (email, set_email) = signal(String::new());
    let (name, set_name) = signal(String::new());
    let (bio, set_bio) = signal(String::new());
    let (submitted, set_submitted) = signal(false);

    let email_ok = Memo::new(move |_| {
        let e = email.get();
        e.contains('@') && e.contains('.')
    });
    let name_ok = Memo::new(move |_| name.get().trim().len() >= 2);
    let steps = ["Account", "Profile", "Review"];

    view! {
        <div>
            <Show when=move || submitted.get()
                  fallback=move || view! {
                      <div>
                          <div class="mb-4 flex gap-2">
                              {steps.iter().enumerate().map(|(i, s)| {
                                  let cls = move || if step.get() == i {
                                      "rounded bg-slate-900 px-3 py-1 text-white"
                                  } else {
                                      "rounded bg-slate-200 px-3 py-1 text-slate-700"
                                  };
                                  view! { <span class=cls>{*s}</span> }
                              }).collect_view()}
                          </div>

                          <Show when=move || step.get() == 0>
                              <div>
                                  <input type="email"
                                         class="rounded border border-slate-300 px-3 py-1.5"
                                         placeholder="Email"
                                         prop:value=move || email.get()
                                         on:input=move |ev| set_email.set(event_target_value(&ev)) />
                                  <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                          disabled=move || !email_ok.get()
                                          on:click=move |_| set_step.set(1)>
                                      "Next"
                                  </button>
                              </div>
                          </Show>

                          <Show when=move || step.get() == 1>
                              <div>
                                  <input class="rounded border border-slate-300 px-3 py-1.5"
                                         placeholder="Name"
                                         prop:value=move || name.get()
                                         on:input=move |ev| set_name.set(event_target_value(&ev)) />
                                  <textarea class="ml-2 rounded border border-slate-300 p-2"
                                            placeholder="Bio"
                                            prop:value=move || bio.get()
                                            on:input=move |ev| set_bio.set(event_target_value(&ev)) />
                                  <div class="mt-2">
                                      <button class="rounded bg-slate-200 px-3 py-1.5"
                                              on:click=move |_| set_step.set(0)>
                                          "Back"
                                      </button>
                                      <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                              disabled=move || !name_ok.get()
                                              on:click=move |_| set_step.set(2)>
                                          "Next"
                                      </button>
                                  </div>
                              </div>
                          </Show>

                          <Show when=move || step.get() == 2>
                              <div>
                                  <p class="text-slate-700">"Email: " {email}</p>
                                  <p class="text-slate-700">"Name: " {name}</p>
                                  <p class="text-slate-700">"Bio: " {bio}</p>
                                  <div class="mt-2">
                                      <button class="rounded bg-slate-200 px-3 py-1.5"
                                              on:click=move |_| set_step.set(1)>
                                          "Back"
                                      </button>
                                      <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                              on:click=move |_| set_submitted.set(true)>
                                          "Submit"
                                      </button>
                                  </div>
                              </div>
                          </Show>
                      </div>
                  }>
                <p class="text-green-600">"Submitted!"</p>
            </Show>
        </div>
    }
}
