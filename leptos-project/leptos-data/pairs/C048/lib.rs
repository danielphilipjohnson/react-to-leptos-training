use leptos::prelude::*;

#[component]
pub fn TimeGreeting(hour: u32) -> impl IntoView {
    let msg = if hour < 12 { "Good morning" } else if hour < 18 { "Good afternoon" } else { "Good evening" };

    view! { <h2 class="text-lg font-semibold text-slate-900">{msg}</h2> }
}
