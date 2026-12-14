use leptos::prelude::*;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal(String::from("leptos"));
    let (results, set_results) = signal::<Option<Vec<String>>>(None);

    Effect::new(move |_| {
        let cancelled = std::rc::Rc::new(std::cell::Cell::new(false));
        set_results.set(None);
        let query_clone = query.get();
        let cancelled_clone = cancelled.clone();
        spawn_local(async move {
            let resp = fetch::Request::new(&format!("/api/search?q={}", query_clone))
                .send()
                .await
                .ok();
            if let Some(resp) = resp {
                let data: Vec<String> = resp.json().await.unwrap_or_default();
                if !cancelled_clone.get() {
                    set_results.set(Some(data));
                }
            }
        });
        move || {
            cancelled.set(true);
        }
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
                        {move || {
                            results
                                .get()
                                .unwrap_or_default()
                                .iter()
                                .map(|r| view! { <li key=r.clone()>{r}</li> })
                                .collect::<Vec<_>>()
                        }}
                    </ul>
                }
            >
                <p class="mt-2 text-slate-500">Loading...</p>
            </Show>
        </div>
    }
}