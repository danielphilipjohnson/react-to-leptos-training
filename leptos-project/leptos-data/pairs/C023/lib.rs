use leptos::prelude::*;

#[component]
pub fn RadioColor() -> impl IntoView {
    let (color, set_color) = signal("red".to_string());
    let colors = vec!["red", "green", "blue"];

    view! {
        <div class="flex items-center gap-4">
            <For each=move || colors.clone()
                 key=|c| *c
                 children=move |c| {
                     let c_owned = c.to_string();
                     let c_label = c.to_string();
                     view! {
                         <label class="flex items-center gap-1 text-slate-700">
                             <input type="radio"
                                    name="color"
                                    value=c
                                    prop:checked=move || color.get() == c_owned
                                    on:change=move |_| set_color.set(c_label.clone()) />
                             {c}
                         </label>
                     }
                 } />
        </div>
    }
}
