use leptos::prelude::*;

#[component]
pub fn FormWithSelect() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (country, set_country) = signal(String::new());
    let (plan, set_plan) = signal(String::new());
    let (submitted, set_submitted) = signal(false);

    let valid = Memo::new(move |_| {
        !name.get().trim().is_empty() && !country.get().is_empty() && !plan.get().is_empty()
    });

    let countries = ["US", "UK", "DE", "FR", "JP"];
    let plans = ["Free", "Pro", "Team"];

    view! {
        <div>
            <Show when=move || submitted.get()
                  fallback=move || view! {
                      <div>
                          <input class="block rounded border border-slate-300 px-3 py-1.5"
                                 placeholder="Name"
                                 prop:value=move || name.get()
                                 on:input=move |ev| set_name.set(event_target_value(&ev)) />
                          <select class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                                  on:change=move |ev| set_country.set(event_target_value(&ev))>
                              <option value="">"Select country..."</option>
                              {countries.iter().map(|c| view! { <option value=*c>{*c}</option> }).collect_view()}
                          </select>
                          <div class="mt-2 flex gap-3">
                              {plans.iter().map(|p| {
                                  let p_str = p.to_string();
                                  let p_checked = p_str.clone();
                                  let p_change = p_str.clone();
                                  let p_label = p.to_string();
                                  view! {
                                      <label class="flex items-center gap-1 text-slate-700">
                                          <input type="radio"
                                                 name="plan"
                                                 value=p_str.clone()
                                                 prop:checked=move || plan.get() == p_checked
                                                 on:change=move |_| set_plan.set(p_change.clone()) />
                                          {p_label}
                                      </label>
                                  }
                              }).collect_view()}
                          </div>
                          <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                                  disabled=move || !valid.get()
                                  on:click=move |_| set_submitted.set(true)>
                              "Submit"
                          </button>
                      </div>
                  }>
                    <div>
                        <p class="text-green-600">
                            {name} " from " {country} " on " {plan} " plan"
                        </p>
                        <button class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                                on:click=move |_| {
                                    set_name.set(String::new());
                                    set_country.set(String::new());
                                    set_plan.set(String::new());
                                    set_submitted.set(false);
                                }>
                            "Reset"
                        </button>
                    </div>
            </Show>
        </div>
    }
}
