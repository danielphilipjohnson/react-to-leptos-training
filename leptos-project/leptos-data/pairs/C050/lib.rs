use leptos::prelude::*;

#[component]
pub fn FileName() -> impl IntoView {
    let (file, set_file) = signal(String::new());

    view! {
        <div>
            <input type="file"
                   class="text-sm text-slate-700"
                   on:change=move |ev| {
                       let v = event_target_value(&ev);
                       set_file.set(v.rsplit('\\').next().unwrap_or("").to_string());
                   } />
            <Show when=move || !file.get().is_empty()>
                <p class="mt-1 text-slate-700">"Selected: " {file}</p>
            </Show>
        </div>
    }
}
