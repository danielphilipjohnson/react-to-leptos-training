use leptos::*;

#[component]
pub fn TitleGreeting(cx: Scope, name: String, formal: bool) -> impl IntoView {
    if formal {
        view! { cx,
            <h1 class="text-xl font-semibold text-slate-900">
                {format!("Good day, {}.", name)}
            </h1>
        }
    } else {
        view! { cx,
            <p class="text-slate-700">
                {format!("Hey {}!", name)}
            </p>
        }
    }
}