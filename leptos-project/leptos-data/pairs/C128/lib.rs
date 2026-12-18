use leptos::prelude::*;

#[component]
pub fn ControlledInput() -> impl IntoView {
    let (value, set_value) = signal(String::new());
    let (uppercase, set_uppercase) = signal(false);

    let display = Memo::new(move |_| {
        let v = value.get();
        if uppercase.get() {
            v.to_uppercase()
        } else {
            v
        }
    });

    view! {
        <div>
            <p class="text-slate-700">
                "Current value: "
                {move || {
                    let d = display.get();
                    if d.is_empty() { "(empty)".to_string() } else { d }
                }}
            </p>
            <input class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Type something..."
                   maxlength="20"
                   prop:value=move || value.get()
                   on:input=move |ev| set_value.set(event_target_value(&ev)) />
            <div class="mt-2 flex gap-2">
                <button class="rounded bg-slate-200 px-3 py-1.5"
                        on:click=move |_| set_value.set(String::new())>
                    "Clear"
                </button>
                <button class=move || if uppercase.get() {
                    "rounded bg-slate-900 px-3 py-1.5 text-white"
                } else {
                    "rounded bg-slate-200 px-3 py-1.5"
                }
                on:click=move |_| set_uppercase.update(|u| *u = !*u)>
                    "Uppercase: " {move || if uppercase.get() { "ON" } else { "OFF" }}
                </button>
            </div>
        </div>
    }
}
