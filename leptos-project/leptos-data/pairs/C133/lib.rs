use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn ContextMenu() -> impl IntoView {
    let (open, set_open) = signal(false);
    let (toast, set_toast) = signal(String::new());

    let action = move |name: &str| {
        set_toast.set(format!("Action: {}", name));
        set_open.set(false);
        if let Ok(_handle) = set_timeout(
            move || set_toast.set(String::new()),
            Duration::from_secs(2),
        ) {}
    };

    view! {
        <div class="relative inline-block">
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_open.update(|o| *o = !*o)>
                "Actions"
            </button>
            <Show when=move || open.get()>
                <div class="absolute left-0 top-full mt-1 w-36 rounded border border-slate-300 bg-white shadow-lg">
                    {["Edit", "Duplicate", "Delete"].iter().map(|item| {
                        let item_str = item.to_string();
                        let item_click = item_str.clone();
                        view! {
                            <button class="block w-full px-3 py-2 text-left text-sm text-slate-700 hover:bg-slate-100"
                                    on:click=move |_| action(&item_click)>
                                {item_str}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </Show>
            <Show when=move || !toast.get().is_empty()>
                <p class="mt-2 rounded bg-slate-800 px-3 py-1.5 text-sm text-white">
                    {toast}
                </p>
            </Show>
        </div>
    }
}
