use leptos::prelude::*;

#[component]
pub fn GalleryLightbox() -> impl IntoView {
    let (selected, set_selected) = signal(None::<String>);
    let imgs: Vec<(String, String)> = vec!["red", "green", "blue"]
        .into_iter()
        .map(|c| (c.to_string(), format!("h-16 w-16 rounded bg-{c}-400")))
        .collect();

    view! {
        <div>
            <div class="flex gap-2">
                <For each=move || imgs.clone()
                     key=|t| t.0.clone()
                     children=move |(c, cls)| view! {
                         <button class=move || cls.clone()
                                 on:click=move |_| set_selected.set(Some(c.clone())) />
                     } />
            </div>
            <Show when=move || selected.get().is_some()>
                <div class="fixed inset-0 flex items-center justify-center bg-black/60"
                     on:click=move |_| set_selected.set(None)>
                    <div class=move || format!("h-48 w-48 rounded bg-{}-500", selected.get().unwrap_or_default()) />
                </div>
            </Show>
        </div>
    }
}
