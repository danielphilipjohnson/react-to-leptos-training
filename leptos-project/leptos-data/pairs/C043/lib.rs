use leptos::prelude::*;

#[component]
pub fn TextLimit() -> impl IntoView {
    let (text, set_text) = signal(String::new());
    let over = Memo::new(move |_| text.get().len() > 10);

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Max 10 chars"
                   prop:value=move || text.get()
                   on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <p class=move || if over.get() { "mt-1 text-red-600" } else { "mt-1 text-slate-500" }>
                {move || text.get().len()} "/10"
            </p>
        </div>
    }
}
