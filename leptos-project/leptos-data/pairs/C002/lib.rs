use leptos::prelude::*;

#[component]
pub fn Toggle() -> impl IntoView {
    let (show, set_show) = signal(true);

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_show.update(|s| *s = !*s)>
                {move || if show.get() { "Hide" } else { "Show" }}
            </button>
            <Show when=move || show.get()>
                <p class="mt-2 text-slate-700">"Now you see me"</p>
            </Show>
        </div>
    }
}
