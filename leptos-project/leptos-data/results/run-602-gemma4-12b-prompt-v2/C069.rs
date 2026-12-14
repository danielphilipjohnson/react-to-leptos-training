use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

#[component]
pub fn ResourceFetch() -> impl IntoView {
    let (query, set_query) = signal("leptos".to_string());
    let (results, set_results) = signal(None::<Vec<String>>());

    create_effect(move |_| {
        let current_query = query.get();
        set_results(None);

        let fetch_data = async move {
            let window = web_sys::window().unwrap();
            let resp_value = window.fetch_with_str(&format!("/api/search?q={}", current_query)).await;
            
            if let Ok(resp) = resp_value {
                let resp = resp.unwrap();
                let json = resp.json().await;
                if let Ok(data) = json {
                    let data: Vec<String> = js_sys::JSON::parse(&data.into()).unwrap().into();
                    set_results.set(Some(data));
                }
            }
        };

        spawn_local(fetch_data);
    });

    let on_input = move |ev: leptos::ev::SubmitEvent| {
        let input = event_target::<HtmlInputElement>().unwrap();
        set_query.set(input.value());
    };

    view! {
        <div>
            <input
                class="rounded border border-slate-300 px-3 py-1.5"
                placeholder="Search"
                prop:value=query
                on:input=move |ev| {
                    let input = event_target::<HtmlInputElement>().unwrap();
                    set_query.set(input.value());
                }
            />
            {move || match results.get() {
                None => view! { <p class="mt-2 text-slate-500">"Loading..."</p> }.into_view(),
                Some(res) => view! {
                    <ul class="mt-2 list-disc pl-5 text-slate-700">
                        {res.into_iter().map(|r| view! { <li key=r.clone()>{r}</li> }).collect_view()}
                    </ul>
                }.into_view()
            }}
        </div>
    }
}