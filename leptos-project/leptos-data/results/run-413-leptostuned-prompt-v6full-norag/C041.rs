use leptos::prelude::*;

#[component]
pub fn ChipToggle() -> impl IntoView {
    let (selected, set_selected) = signal(vec!["rust"]);
    let tags = vec!["react", "rust", "wasm", "signals"];

    view! {
        <div class="flex flex-wrap gap-2">
            {for t in tags.clone()
                .into_iter()
                .map(|t| (t, selected.get().contains(t)))
                .collect::<Vec<_>>()
                .into_view()}
                key=|(t, _)| t
                fallback=move || view! {}
                children=move |(t, active)| {
                    let t_clone = t.clone();
                    view! {
                        <button class=move || if active { "rounded-full bg-slate-900 px-3 py-1 text-sm text-white" } else { "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700" }
                                on:click=move |_| set_selected.update(|s| if s.contains(&t_clone) { s.retain(|x| *x != t_clone); } else { s.push(t_clone.clone()); })>
                            {t}
                        </button>
                    }
                }}
        </div>
    }
}