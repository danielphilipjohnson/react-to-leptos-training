use leptos::prelude::*;

#[component]
fn UserBadge(name: Option<String>) -> impl IntoView {
    let has_name = name.is_some();
    let display = name.unwrap_or_else(|| "Anonymous".to_string());

    view! {
        <span class=move || if has_name {
            "rounded bg-slate-200 px-2 py-1 text-sm text-slate-700"
        } else {
            "rounded bg-slate-100 px-2 py-1 text-sm text-slate-400"
        }>
            {display}
        </span>
    }
}

#[component]
pub fn OptionProp() -> impl IntoView {
    view! {
        <div class="flex gap-2">
            <UserBadge name=Some("Alice".to_string()) />
            <UserBadge name=None />
        </div>
    }
}
