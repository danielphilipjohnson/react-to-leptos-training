use leptos::prelude::*;

#[component]
pub fn CollapsibleSidebar() -> impl IntoView {
    let (open, set_open) = signal(true);

    view! {
        <div class="flex">
            <aside class=move || if open.get() { "w-40 bg-slate-100 p-3" } else { "w-0 overflow-hidden" }>
                <p class="text-slate-700">"Nav"</p>
            </aside>
            <button class="m-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_open.update(|o| *o = !*o)>
                {move || if open.get() { "Collapse" } else { "Expand" }}
            </button>
        </div>
    }
}
