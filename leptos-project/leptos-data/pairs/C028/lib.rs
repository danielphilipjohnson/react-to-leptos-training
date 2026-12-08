use leptos::prelude::*;

#[component]
pub fn Modal() -> impl IntoView {
    let (open, set_open) = signal(false);

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_open.set(true)>
                "Open modal"
            </button>
            <Show when=move || open.get()>
                <div class="fixed inset-0 flex items-center justify-center bg-black/50">
                    <div class="rounded bg-white p-6 shadow-lg">
                        <p class="text-slate-900">"Hello from the modal"</p>
                        <button class="mt-3 rounded bg-slate-200 px-3 py-1.5"
                                on:click=move |_| set_open.set(false)>
                            "Close"
                        </button>
                    </div>
                </div>
            </Show>
        </div>
    }
}
