use leptos::prelude::*;

#[component]
pub fn ChatUI() -> impl IntoView {
    let (messages, set_messages) = signal(Vec::<(u32, String)>::new());
    let (input, set_input) = signal(String::new());
    let (next_id, set_next_id) = signal(0u32);

    let send = move || {
        let text = input.get().trim().to_string();
        if text.is_empty() {
            return;
        }
        let id = next_id.get();
        set_next_id.update(|n| *n += 1);
        set_messages.update(|m| m.push((id, format!("[{}] {}", id + 1, text))));
        set_input.set(String::new());
    };

    view! {
        <div>
            <div class="h-48 overflow-y-auto rounded border border-slate-300 p-2">
                <Show when=move || messages.get().is_empty()
                      fallback=move || view! {
                          <For each=move || messages.get()
                               key=|(id, _)| *id
                               children=move |(_, text)| view! {
                                   <p class="text-slate-700">{text}</p>
                               } />
                      }>
                    <p class="text-slate-400">"No messages yet"</p>
                </Show>
            </div>
            <div class="mt-2 flex gap-2">
                <input class="flex-1 rounded border border-slate-300 px-3 py-1.5"
                       placeholder="Type a message..."
                       prop:value=move || input.get()
                       on:input=move |ev| set_input.set(event_target_value(&ev))
                       on:keydown=move |ev| {
                           if ev.key() == "Enter" { send(); }
                       } />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| send()>
                    "Send"
                </button>
                <button class="rounded bg-slate-200 px-3 py-1.5"
                        on:click=move |_| set_messages.set(Vec::new())>
                    "Clear"
                </button>
            </div>
        </div>
    }
}
