use leptos::prelude::*;

#[component]
pub fn OnlineStatus() -> impl IntoView {
    let (online, set_online) = signal(true);

    view! {
        <button class="flex items-center gap-2 text-slate-700"
                on:click=move |_| set_online.update(|o| *o = !*o)>
            <span class=move || if online.get() { "h-3 w-3 rounded-full bg-green-500" } else { "h-3 w-3 rounded-full bg-slate-300" } />
            {move || if online.get() { "Online" } else { "Offline" }}
        </button>
    }
}
