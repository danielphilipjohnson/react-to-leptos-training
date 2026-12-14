use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let results = create_resource(
        move || query.get(),
        move |q| async move {
            let resp = fetch(format!("/api/search?q={}", q)).await.unwrap();
            resp.json::<Vec<String>>().await.unwrap()
        },
    );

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
                fallback=|| view! { <p class="mt-2 text-slate-500">"Loading..."</p> }
            >
                {move || {
                    results
                        .get()
                        .map(|list| {
                            view! {
                                <ul class="mt-2 list-disc pl-5 text-slate-700">
                                    {list.iter().map(|r| view! { <li>{r}</li> })}
                                </ul>
                            }
                        })
                        .unwrap_or_default()
                }}
            </Show>
        </div>
    }
}