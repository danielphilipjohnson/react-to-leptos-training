use leptos::prelude::*;

#[component]
pub fn AttrBinding() -> impl IntoView {
    let (src, set_src) = signal("/img/cat.png".to_string());
    let (alt, set_alt) = signal("A cat".to_string());
    let (title, set_title) = signal("Cat photo".to_string());

    view! {
        <div>
            <img src=move || src.get()
                 alt=move || alt.get()
                 title=move || title.get()
                 class="h-24 w-24 rounded" />
            <div class="mt-2 flex flex-col gap-1">
                <button class="rounded bg-slate-200 px-3 py-1.5 text-sm"
                        on:click=move |_| set_src.set("/img/dog.png".to_string())>
                    "Change src"
                </button>
                <button class="rounded bg-slate-200 px-3 py-1.5 text-sm"
                        on:click=move |_| set_alt.set("A dog".to_string())>
                    "Change alt"
                </button>
                <button class="rounded bg-slate-200 px-3 py-1.5 text-sm"
                        on:click=move |_| set_title.set("Dog photo".to_string())>
                    "Change title"
                </button>
                <button class="rounded bg-slate-900 px-3 py-1.5 text-sm text-white"
                        on:click=move |_| {
                            set_src.set("/img/cat.png".to_string());
                            set_alt.set("A cat".to_string());
                            set_title.set("Cat photo".to_string());
                        }>
                    "Reset all"
                </button>
            </div>
        </div>
    }
}
