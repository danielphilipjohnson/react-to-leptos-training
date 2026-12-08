use leptos::prelude::*;

#[component]
pub fn ProgressBar(percent: u32) -> impl IntoView {
    view! {
        <div class="h-2 w-full rounded bg-slate-200">
            <div class="h-2 rounded bg-slate-900"
                 style:width=move || format!("{}%", percent.min(100)) />
        </div>
    }
}
