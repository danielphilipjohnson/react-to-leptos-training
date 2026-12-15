use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
    let (step, set_step) = signal(0i32);
    let (name, set_name) = signal(String::new());

    view! {
        <div>
            <Show when=move || step.get() == 0
                  fallback=move || {
                      let name_clone = name.get();
                      view! {
                          <div>
                              <p class="text-slate-700">{format!("Hello, {}!", name_clone)}</p>
                              <button class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                                      on:click=move |_| set_step.set(0)>
                                  "Back"
                              </button>
                          </div>
                      }
                  }>
                <div>
                    <input class="rounded border border-slate-300 px-3 py-1.5"
                           placeholder="Name"
                           prop:value=move || name.get()
                           on:input=move |ev| set_name.set(event_target_value(&ev)) />
                    <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || name.get().is_empty()
                            on:click=move |_| set_step.set(1)>
                        "Next"
                    </button>
                </div>
            </Show>
        </div>
    }
}