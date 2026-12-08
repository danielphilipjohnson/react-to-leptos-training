use leptos::prelude::*;

#[component]
pub fn TagInput() -> impl IntoView {
    let (tags, set_tags) = signal(Vec::<String>::new());
    let (text, set_text) = signal(String::new());

    view! {
        <div>
            <div class="flex gap-2">
                <input class="rounded border border-slate-300 px-3 py-1.5"
                       placeholder="Add tag"
                       prop:value=move || text.get()
                       on:input=move |ev| set_text.set(event_target_value(&ev)) />
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        on:click=move |_| {
                            let t = text.get().trim().to_string();
                            if !t.is_empty() && !tags.get().contains(&t) {
                                set_tags.update(|v| v.push(t));
                            }
                            set_text.set(String::new());
                        }>
                    "Add"
                </button>
            </div>
            <div class="mt-2 flex flex-wrap gap-2">
                <For each=move || tags.get()
                     key=|t| t.clone()
                     children=move |t| view! {
                         <span class="rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700">{t}</span>
                     } />
            </div>
        </div>
    }
}
