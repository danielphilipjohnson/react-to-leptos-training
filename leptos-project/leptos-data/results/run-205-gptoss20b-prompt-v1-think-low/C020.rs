use leptos::*;

#[component]
pub fn Card(cx: Scope, title: String, body: String) -> impl IntoView {
    view! { cx,
        <div class="rounded border border-slate-200 p-4 shadow-sm">
            <h2 class="text-lg font-semibold text-slate-900">{title}</h2>
            <p class="mt-1 text-slate-600">{body}</p>
        </div>
    }
}