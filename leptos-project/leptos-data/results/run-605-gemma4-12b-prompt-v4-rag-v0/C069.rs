use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal(String::from("leptos"));
    let (results, set_results) = signal(Option::<Vec<String>>::None);

    Effect::new(move |_| {
        set_results.set(None);
        let q = query.get();
        
        let _ = js_sys::fetch_with_str(&format!("/api/search?q={}", q))
            .then(|res| {
                let _ = res.ok().then(|res| {
                    let _ = res.json().then(|data| {
                        set_results.set(Some(data.into()));
                        Default::default()
                    })
                })
            });
    });

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            <Show
                when=move || results.get().is_none()
                fallback=|| view! {
                    <ul class="mt-2 list-disc pl-5 text-slate-700">
                        <For
                            each=move || results.get().clone().flatten()
                            key=|r| r.clone()
                            children=move |r| view! { <li>{r}</li> }
                        />
                    </ul>
                }
            >
                <p class="mt-2 text-slate-500">Loading...</p>
            </Show>
        </div>
    }
}