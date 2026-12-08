use leptos::prelude::*;

#[component]
pub fn CounterPersist() -> impl IntoView {
    let initial = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item("count").ok().flatten())
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0);
    let (count, set_count) = signal(initial);

    Effect::new(move |_| {
        let c = count.get();
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item("count", &c.to_string());
        }
    });

    view! {
        <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_count.update(|n| *n += 1)>
            {count}
        </button>
    }
}
