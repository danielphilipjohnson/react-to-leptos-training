use leptos::prelude::*;

#[component]
pub fn ImageFallback() -> impl IntoView {
    let (broken, set_broken) = signal(false);

    view! {
        <div>
            <Show when=move || broken.get()
                  fallback=move || view! {
                      <img src="https://example.com/missing.png"
                           alt="demo"
                           class="h-24 w-32 rounded object-cover"
                           on:error=move |_| set_broken.set(true) />
                  }>
                <div class="flex h-24 w-32 items-center justify-center rounded bg-slate-200 text-slate-500">
                    "No image"
                </div>
            </Show>
        </div>
    }
}
