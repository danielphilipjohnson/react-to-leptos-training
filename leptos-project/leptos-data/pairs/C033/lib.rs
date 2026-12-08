use leptos::prelude::*;

#[component]
pub fn ReadMore() -> impl IntoView {
    let (expanded, set_expanded) = signal(false);
    let long = "Leptos is a fine-grained reactive framework for Rust. It compiles to WebAssembly and updates the DOM surgically, so components stay fast even as apps grow.";

    view! {
        <div class="max-w-md">
            <p class="text-slate-700">
                {move || if expanded.get() { long.to_string() } else { format!("{}...", &long[..60]) }}
            </p>
            <button class="mt-1 text-sm font-medium text-slate-900 underline"
                    on:click=move |_| set_expanded.update(|e| *e = !*e)>
                {move || if expanded.get() { "Read less" } else { "Read more" }}
            </button>
        </div>
    }
}
