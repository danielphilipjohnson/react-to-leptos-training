use leptos::prelude::*;

#[component]
pub fn StepForm() -> impl IntoView {
    let (step, set_step) = signal(0);
    let (name, set_name) = signal(String::new());

    view! {
        <div>
            {move || if step.get() == 0 {
                let name_clone = name.get().clone();
                view! {
                    <input class="rounded border border-slate-300 px-3 py-1.5"
                           placeholder="Name"
                           prop:value=move || name_clone.clone()
                           on:input=move |ev| set_name.set(event_target_value(&ev)) />
                    <button class="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                            disabled=move || name_clone.is_empty()
                            on:click=move |_| set_step.update(|s| *s = 1)>
                        "Next"
                    </button>
                }
            } else {
                let name_clone = name.get();
                view! {
                    <p class="text-slate-700">{"Hello, "}{name_clone}!"</p>
                    <button class="mt-2 rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_step.update(|s| *s = 0)>
                        "Back"
                    </button>
                }
            }}
        </div>
    }
}
```