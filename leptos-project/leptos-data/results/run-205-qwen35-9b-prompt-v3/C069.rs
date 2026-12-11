use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let query = create_signal("leptos".to_string());
    let results = create_signal::<Option<Vec<String>>>(None);

    Effect::new(move |_| {
        let query = query.read().clone();
        fetch(&format!("/api/search?q={}", query))
            .then(|r| r.json())
            .then(|data| {
                if !cancelled() {
                    results.set(Some(data));
                }
            });
    })
    .run();

    let cancelled = move || false;
    Effect::new(move |_| {
        let query = query.read().clone();
        fetch(&format!("/api/search?q={}", query))
            .then(|r| r.json())
            .then(|data| {
                if !cancelled() {
                    results.set(Some(data));
                }
            });
    })
    .run();

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(target_value(&ev))
            />
            <Show
                when=move || results.get().is_none()
                fallback=|| {
                    view! {}
                }
            >
                <p class="mt-2 text-slate-500">Loading...</p>
            </Show>
            <Show
                when=move || results.get().is_some()
                fallback=|| {
                    view! {}
                }
            >
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For
                        each=move || results.get().unwrap()
                        key=|r| r.clone()
                        children=move |r| {
                            view! {
                                <li>{r}</li>
                            }
                        }
                    />
                </ul>
            </Show>
        </div>
    }
}