use leptos::prelude::*;

#[component]
pub fn ThemePersist() -> impl IntoView {
    let initial = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item("theme").ok().flatten())
        .unwrap_or_else(|| "light".to_string());
    let (dark, set_dark) = signal(initial == "dark");

    Effect::new(move |_| {
        let d = dark.get();
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item("theme", if d { "dark" } else { "light" });
        }
    });

    view! {
        <button class=move || if dark.get() { "rounded bg-slate-900 px-3 py-1.5 text-white" } else { "rounded bg-slate-200 px-3 py-1.5 text-slate-900" }
                on:click=move |_| set_dark.update(|d| *d = !*d)>
            {move || if dark.get() { "Dark" } else { "Light" }}
        </button>
    }
}
