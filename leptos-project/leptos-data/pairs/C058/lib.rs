use leptos::prelude::*;

#[component]
pub fn DropdownMenu() -> impl IntoView {
    let (open, set_open) = signal(false);

    view! {
        <div class="relative">
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_open.update(|o| *o = !*o)>
                "Menu"
            </button>
            <Show when=move || open.get()>
                <div class="absolute mt-1 w-40 rounded border border-slate-200 bg-white py-1 shadow-lg">
                    <button class="block w-full px-4 py-1.5 text-left text-slate-700 hover:bg-slate-100"
                            on:click=move |_| set_open.set(false)>
                        "Profile"
                    </button>
                    <button class="block w-full px-4 py-1.5 text-left text-slate-700 hover:bg-slate-100"
                            on:click=move |_| set_open.set(false)>
                        "Logout"
                    </button>
                </div>
            </Show>
        </div>
    }
}
