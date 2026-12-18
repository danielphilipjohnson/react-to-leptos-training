use leptos::prelude::*;

#[component]
pub fn SplitPanel() -> impl IntoView {
    let (text, set_text) = signal("Hello, Leptos!".to_string());
    let char_count = Memo::new(move |_| text.get().len());

    view! {
        <div class="flex gap-4">
            <div class="flex-1 rounded border border-slate-300 p-3">
                <h3 class="text-sm font-semibold text-slate-500">"Preview"</h3>
                <p class="mt-2 text-slate-700">{text}</p>
                <p class="mt-1 text-sm text-slate-400">{char_count} " characters"</p>
            </div>
            <div class="flex-1">
                <h3 class="text-sm font-semibold text-slate-500">"Editor"</h3>
                <textarea class="mt-2 w-full rounded border border-slate-300 p-2"
                          rows=4
                          prop:value=move || text.get()
                          on:input=move |ev| set_text.set(event_target_value(&ev)) />
            </div>
        </div>
    }
}
