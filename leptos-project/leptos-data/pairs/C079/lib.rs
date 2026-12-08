use leptos::prelude::*;

#[component]
pub fn ChatBubbles() -> impl IntoView {
    let (msgs, set_msgs) = signal(vec!["Hello".to_string()]);
    let (text, set_text) = signal(String::new());

    view! {
        <div>
            <div class="flex flex-col gap-1">
                <For each=move || msgs.get()
                     key=|m| m.clone()
                     children=move |m| view! {
                         <span class="w-fit rounded bg-slate-200 px-3 py-1 text-sm text-slate-800">{m}</span>
                     } />
            </div>
            <div class="mt-2 flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| {
                            let t = text.get().trim().to_string();
                            if !t.is_empty() {
                                set_msgs.update(|m| m.push(t));
                            }
                            set_text.set(String::new());
                        }>
                    "Send"
                </button>
            </div>
        </div>
    }
}
