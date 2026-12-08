use leptos::prelude::*;

#[component]
pub fn Breadcrumb(crumbs: Vec<String>) -> impl IntoView {
    let last = crumbs.len().saturating_sub(1);
    let items: Vec<(usize, String)> = crumbs
        .into_iter()
        .enumerate()
        .map(|(i, c)| (i, c))
        .collect();

    view! {
        <nav class="text-sm text-slate-500">
            <For each=move || items.clone()
                 key=|c| c.0
                 children=move |(idx, c)| view! {
                     <span>
                         {move || if idx > 0 { " / " } else { "" }}
                         <span class=move || if idx == last { "font-semibold text-slate-900" } else { "" }>{c}</span>
                     </span>
                 } />
        </nav>
    }
}
