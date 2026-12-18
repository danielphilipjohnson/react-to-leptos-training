use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn StorageDraft() -> impl IntoView {
    let initial_name = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item("storage-draft-name").ok().flatten())
        .unwrap_or_default();
    let initial_email = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item("storage-draft-email").ok().flatten())
        .unwrap_or_default();

    let (name, set_name) = signal(initial_name);
    let (email, set_email) = signal(initial_email);
    let (saved, set_saved) = signal(false);

    Effect::new(move |_| {
        let n = name.get();
        let e = email.get();
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item("storage-draft-name", &n);
            let _ = storage.set_item("storage-draft-email", &e);
        }
        set_saved.set(true);
        if let Ok(handle) = set_timeout(move || set_saved.set(false), Duration::from_millis(1500)) {
            on_cleanup(move || handle.clear());
        }
    });

    view! {
        <div>
            <input class="block rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Name"
                   prop:value=move || name.get()
                   on:input=move |ev| set_name.set(event_target_value(&ev)) />
            <input type="email"
                   class="mt-2 block rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Email"
                   prop:value=move || email.get()
                   on:input=move |ev| set_email.set(event_target_value(&ev)) />
            <div class="mt-2 flex items-center gap-2">
                <button class="rounded bg-slate-200 px-3 py-1.5"
                        on:click=move |_| {
                            set_name.set(String::new());
                            set_email.set(String::new());
                            if let Ok(Some(storage)) = window().local_storage() {
                                let _ = storage.delete("storage-draft-name");
                                let _ = storage.delete("storage-draft-email");
                            }
                        }>
                    "Clear draft"
                </button>
                <Show when=move || saved.get()>
                    <span class="text-sm text-green-600">"Saved"</span>
                </Show>
            </div>
        </div>
    }
}
