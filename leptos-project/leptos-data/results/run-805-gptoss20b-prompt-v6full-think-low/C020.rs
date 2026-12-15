use leptos::prelude::*;

#[component]
pub fn Card(title: String, body: String) -> impl IntoView {
    let title_clone = title.clone();
    let body_clone = body.clone();
    view! {
        <div class="rounded border border-slate-200 p-4 shadow-sm">
            <h2 class="text-lg font-semibold text-slate-900">{title_clone}</h2>
            <p class="mt-1 text-slate-600">{body_clone}</p>
        </div>
    }
}