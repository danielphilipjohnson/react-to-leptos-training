use leptos::prelude::*;

#[component]
pub fn NotifyPrefs() -> impl IntoView {
    let (sel, set_sel) = signal(vec!["Email".to_string()]);
    let opts = vec!["Email", "SMS", "Push"];

    view! {
        <div>
            <For each=move || opts.clone()
                 key=|o| *o
                 children=move |o| {
                     let o_owned = o.to_string();
                     let o_toggle = o.to_string();
                     view! {
                         <label class="mr-4 flex items-center gap-1 text-slate-700">
                             <input type="checkbox"
                                    prop:checked=move || sel.get().contains(&o_owned)
                                    on:change=move |_| set_sel.update(|s| {
                                        if s.contains(&o_toggle) { s.retain(|x| *x != o_toggle); } else { s.push(o_toggle.clone()); }
                                    }) />
                             {o}
                         </label>
                     }
                 } />
            <p class="mt-2 text-sm text-slate-500">{move || sel.get().len()} " selected"</p>
        </div>
    }
}
