use leptos::prelude::*;

#[component]
pub fn Toast() -> impl IntoView {
    let (visible, set_visible) = signal(false);

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_visible.set(true)>
                "Save"
            </button>
            <Show when=move || visible.get()>
                <div class="mt-2 rounded bg-slate-900 px-4 py-2 text-white">"Saved successfully"</div>
            </Show>
        </div>
    }
}
