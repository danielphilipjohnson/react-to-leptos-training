use leptos::prelude::*;

#[component]
pub fn LoginGate() -> impl IntoView {
    let (logged_in, set_logged_in) = signal(false);

    view! {
        <div>
            <Show when=move || logged_in.get()
                  fallback=move || view! { <p class="text-slate-500">"Please log in"</p> }>
                <p class="text-slate-700">"Welcome back!"</p>
            </Show>
            <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_logged_in.update(|l| *l = !*l)>
                {move || if logged_in.get() { "Log out" } else { "Log in" }}
            </button>
        </div>
    }
}
