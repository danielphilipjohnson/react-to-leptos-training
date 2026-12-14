use leptos::prelude::*;
use std::time::Duration;

async fn fake_fetch(query: String) -> Vec<String> {
    // Placeholder for actual fetch logic
    vec![format!("Result for {}", query), format!("Another {}", query)]
}

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal(String::from("leptos"));
    let resource = create_resource(
        move || query.get(),
        move |q| async move { fake_fetch(q).await },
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
                when=move || resource.get().is_some()
                fallback=|| view! { <p class="mt-2 text-slate-500">"Loading..."</p> }
            >
                {move || {
                    let results = resource.get().unwrap_or_default();
                    view! {
                        <ul class="mt-2 list-disc pl-5 text-slate-700">
                            <For
                                each=move || results.clone()
                                key=|r| r.clone()
                                children=move |r| view! { <li>{r}</li> }
                            />
                        </ul>
                    }
                }}
            </Show>
        </div>
    }
}