use leptos::prelude::*;

#[component]
pub fn ConfirmDialog() -> impl IntoView {
    let (confirming, set_confirming) = signal(false);
    let (deleted, set_deleted) = signal(false);

    view! {
        <div>
            <Show when=move || deleted.get()>
                <p class="text-slate-500">"Item deleted"</p>
            </Show>
            <Show when=move || !deleted.get()>
                <button class="rounded bg-red-600 px-3 py-1.5 text-white"
                        on:click=move |_| set_confirming.set(true)>
                    "Delete"
                </button>
            </Show>
            <Show when=move || confirming.get() && !deleted.get()>
                <div class="mt-2 flex gap-2">
                    <button class="rounded bg-red-600 px-3 py-1.5 text-white"
                            on:click=move |_| {
                                set_deleted.set(true);
                                set_confirming.set(false);
                            }>
                        "Confirm"
                    </button>
                    <button class="rounded bg-slate-200 px-3 py-1.5"
                            on:click=move |_| set_confirming.set(false)>
                        "Cancel"
                    </button>
                </div>
            </Show>
        </div>
    }
}
