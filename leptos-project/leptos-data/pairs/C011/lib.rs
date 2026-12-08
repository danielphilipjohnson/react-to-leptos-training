use leptos::prelude::*;

#[component]
pub fn SelectColor() -> impl IntoView {
    let (color, set_color) = signal("red".to_string());

    view! {
        <div>
            <select class="rounded border border-slate-300 px-3 py-1.5"
                    prop:value=move || color.get()
                    on:change=move |ev| set_color.set(event_target_value(&ev))>
                <option value="red">"Red"</option>
                <option value="green">"Green"</option>
                <option value="blue">"Blue"</option>
            </select>
            <p class="mt-2 text-slate-700">"Selected: " {color}</p>
        </div>
    }
}
