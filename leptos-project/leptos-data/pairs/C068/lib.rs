use leptos::prelude::*;

#[component]
pub fn CountryCity() -> impl IntoView {
    let (country, set_country) = signal("FR".to_string());
    let (city, set_city) = signal("Paris".to_string());
    let cities = Memo::new(move |_| match country.get().as_str() {
        "DE" => vec!["Berlin".to_string(), "Munich".to_string()],
        _ => vec!["Paris".to_string(), "Lyon".to_string()],
    });

    view! {
        <div class="flex gap-2">
            <select class="rounded border border-slate-300 px-3 py-1.5"
                    prop:value=move || country.get()
                    on:change=move |ev| set_country.set(event_target_value(&ev))>
                <option value="FR">"France"</option>
                <option value="DE">"Germany"</option>
            </select>
            <select class="rounded border border-slate-300 px-3 py-1.5"
                    prop:value=move || city.get()
                    on:change=move |ev| set_city.set(event_target_value(&ev))>
                <For each=move || cities.get()
                     key=|c| c.clone()
                     children=move |c| {
                         let v = c.clone();
                         view! { <option value=v>{c}</option> }
                     } />
            </select>
        </div>
    }
}
