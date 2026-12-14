use leptos::prelude::*;
use std::time::Duration;

async fn dummy_fetch(query: String) -> Vec<String> {
    // Simulate an async fetch; replace with real fetch logic if available.
    // For demonstration, return some dummy data after a short delay.
    // Note: In a real application, you would use gloo::net::http::Request or similar.
    // Here we just return a vector containing the query repeated.
    vec![query.clone(), format!("{}-result-1", query), format!("{}-result-2", query)]
}

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal(String::from("leptos"));
    let query_signal = query.clone();

    let results = Resource::new(
        move || query_signal.get(),
        move |q| async move { dummy_fetch(q).await },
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
                when=move || results.is_none()
                fallback=|| view! { <p class="mt-2 text-slate-500">"Loading..."</p> }
            >
                { move || {
                    results
                        .get()
                        .map(|list| {
                            view! {
                                <ul class="mt-2 list-disc pl-5 text-slate-700">
                                    <For
                                        each=move || list.clone()
                                        key=|item| item.clone()
                                        children=move |item| view! { <li>{item}</li> }
                                    />
                                </ul>
                            }
                        })
                        .unwrap_or_default()
                } }
            </Show>
        </div>
    }
}