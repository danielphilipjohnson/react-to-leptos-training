use leptos::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;

#[component]
pub fn ResourceFetch(cx: Scope) -> impl IntoView {
    let (query, set_query) = create_signal(cx, "leptos".to_string());
    let (results, set_results) = create_signal(cx, Option::<Vec<String>>::None);

    create_effect(cx, move |_| {
        let q = query.get();
        set_results.set(None);

        let cancelled = Rc::new(Cell::new(false));
        let cancelled_clone = cancelled.clone();

        spawn_local(async move {
            let url = format!("/api/search?q={}", q);
            let resp = fetch_with_str(&url).await;
            if let Ok(resp) = resp {
                if let Ok(json) = resp.json::<Vec<String>>().await {
                    if !cancelled_clone.get() {
                        set_results.set(Some(json));
                    }
                }
            }
        });

        move || {
            cancelled.set(true);
        }
    });

    view! { cx,
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=query
                on:input=move |ev| {
                    let input: HtmlInputElement = ev.target_unchecked_into();
                    set_query.set(input.value());
                }
            />
            {move || {
                match results.get() {
                    None => view! { cx, <p class="mt-2 text-slate-500">"Loading..."</p> }.into_view(cx),
                    Some(list) => view! { cx,
                        <ul class="mt-2 list-disc pl-5 text-slate-700">
                            {list.iter().map(|r| view! { cx, <li key=r>{r}</li> }).collect::<Vec<_>>()}
                        </ul>
                    }.into_view(cx),
                }
            }}
        </div>
    }
}