use leptos::prelude::*;

#[component]
pub fn MountEffect() -> impl IntoView {
    let (status, set_status) = signal("unmounted");

    Effect::new(move || {
        set_status.set("mounted");
        on_cleanup(move || set_status.set("unmounted"));
    });

    view! { <p class="text-slate-700">{status}</p> }
}
