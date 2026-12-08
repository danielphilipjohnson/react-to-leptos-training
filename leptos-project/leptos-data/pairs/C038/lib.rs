use leptos::prelude::*;

#[component]
pub fn BadgeList(tags: Vec<String>) -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-2">
            <For each=move || tags.clone()
                 key=|t| t.clone()
                 children=move |t| view! {
                     <span class="rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700">{t}</span>
                 } />
        </div>
    }
}
