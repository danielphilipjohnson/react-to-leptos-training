use leptos::prelude::*;

#[component]
pub fn Tabs() -> impl IntoView {
    let (active, set_active) = signal(0usize);
    let tabs = vec![
        (0usize, "Profile".to_string()),
        (1usize, "Settings".to_string()),
        (2usize, "Billing".to_string()),
    ];

    view! {
        <div>
            <div class="flex gap-2 border-b border-slate-200">
                <For each=move || tabs.clone()
                     key=|t| t.0
                     children=move |(i, t)| view! {
                         <button class=move || if active.get() == i { "border-b-2 border-slate-900 px-3 py-1.5 font-medium" } else { "px-3 py-1.5 text-slate-500" }
                                 on:click=move |_| set_active.set(i)>
                             {t}
                         </button>
                     } />
            </div>
            <Show when=move || active.get() == 0><p class="mt-2 text-slate-700">"Profile panel"</p></Show>
            <Show when=move || active.get() == 1><p class="mt-2 text-slate-700">"Settings panel"</p></Show>
            <Show when=move || active.get() == 2><p class="mt-2 text-slate-700">"Billing panel"</p></Show>
        </div>
    }
}
