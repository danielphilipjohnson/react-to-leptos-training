use leptos::prelude::*;

#[component]
pub fn CharCount() -> impl IntoView {
    let (text, set_text) = signal(String::new());
    let len = Memo::new(move |_| text.get().len());

    view! {
        <div>
            <textarea class="w-full rounded border border-slate-300 p-2"
                      placeholder="Type something"
                      prop:value=move || text.get()
                      on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <p class="mt-1 text-sm text-slate-500">{len} "/280"</p>
        </div>
    }
}
