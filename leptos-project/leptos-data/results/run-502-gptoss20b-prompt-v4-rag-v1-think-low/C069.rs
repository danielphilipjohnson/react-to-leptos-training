use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal::<Option<Vec<String>>>(None);

    Effect::new(move |_| {
        set_results.set(None);
        let q = query.get();
        spawn_local(async move {
            let resp = gloo::net::http::Request::get(&format!("/api/search?q={}", q))
                .send()
                .await
                .ok();
            if let Some(r) = resp {
                if let Ok(json) = r.json::<Vec<String>>().await {
                    set_results.set(Some(json));
                }
            }
        });
    });

    view! {
        <div>
            <input class="rounded border border-slate-300 px-3 py-1.5"
                   placeholder="Search"
                   prop:value=move || query.get()
                   on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <Show when=move || results.get().is_none() fallback=|| view! {
                <ul class="mt-2 list-disc pl-5 text-slate-700">
                    <For each=move || results.get().unwrap_or_default()
                         key=|r| r.clone()
                         children=move |r| view! { <li>{r}</li> } />
                </ul>
            }>
                <p class="mt-2 text-slate-500">"Loading..."</p>
            </Show>
        </div>
    }
}