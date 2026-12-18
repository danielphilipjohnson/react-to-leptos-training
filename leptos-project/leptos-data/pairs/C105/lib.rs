use leptos::prelude::*;

#[component]
pub fn MultiStepForm() -> impl IntoView {
    let (step, set_step) = signal(0usize);
    let (name, set_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (street, set_street) = signal(String::new());
    let (city, set_city) = signal(String::new());
    let (submitted, set_submitted) = signal(false);

    let details_ok = Memo::new(move |_| {
        !name.get().trim().is_empty() && !email.get().trim().is_empty()
    });
    let address_ok = Memo::new(move |_| {
        !street.get().trim().is_empty() && !city.get().trim().is_empty()
    });

    view! {
        <div>
            <Show when=move || submitted.get()
                  fallback=move || view! {
                      <div>
                          <Show when=move || step.get() == 0>
                              <div>
                                  <h2 class="text-lg font-semibold text-slate-700">"Details"</h2>
                                  <input class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                                         placeholder="Name"
                                         prop:value=move || name.get()
                                         on:input=move |ev| set_name.set(event_target_value(&ev)) />
                                  <input type="email"
                                         class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                                         placeholder="Email"
                                         prop:value=move || email.get()
                                         on:input=move |ev| set_email.set(event_target_value(&ev)) />
                                  <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                          disabled=move || !details_ok.get()
                                          on:click=move |_| set_step.set(1)>
                                      "Continue"
                                  </button>
                              </div>
                          </Show>

                          <Show when=move || step.get() == 1>
                              <div>
                                  <h2 class="text-lg font-semibold text-slate-700">"Address"</h2>
                                  <input class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                                         placeholder="Street"
                                         prop:value=move || street.get()
                                         on:input=move |ev| set_street.set(event_target_value(&ev)) />
                                  <input class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                                         placeholder="City"
                                         prop:value=move || city.get()
                                         on:input=move |ev| set_city.set(event_target_value(&ev)) />
                                  <div class="mt-2">
                                      <button class="rounded bg-slate-200 px-3 py-1.5"
                                              on:click=move |_| set_step.set(0)>
                                          "Back"
                                      </button>
                                      <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                              disabled=move || !address_ok.get()
                                              on:click=move |_| set_step.set(2)>
                                          "Continue"
                                      </button>
                                  </div>
                              </div>
                          </Show>

                          <Show when=move || step.get() == 2>
                              <div>
                                  <h2 class="text-lg font-semibold text-slate-700">"Confirmation"</h2>
                                  <p class="text-slate-700">"Name: " {name}</p>
                                  <p class="text-slate-700">"Email: " {email}</p>
                                  <p class="text-slate-700">"Street: " {street}</p>
                                  <p class="text-slate-700">"City: " {city}</p>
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
                <p class="text-green-600">"Form submitted!"</p>
            </Show>
        </div>
    }
}
