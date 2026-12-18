use leptos::prelude::*;

#[component]
pub fn PaginatedResults() -> impl IntoView {
    let items = AsyncDerived::new_unsync(move || async move {
        (1..=23).map(|i| format!("Item {i}")).collect::<Vec<String>>()
    });
    let (page, set_page) = signal(0usize);
    let per = 5usize;

    let pages = Memo::new(move |_| {
        let len = items.get().map(|v| v.len()).unwrap_or(0);
        len.div_ceil(per)
    });
    let visible = Memo::new(move |_| {
        let p = page.get();
        items.get().map(|v| {
            v[p * per..(p * per + per).min(v.len())].to_vec()
        }).unwrap_or_default()
    });

    view! {
        <div>
            <ul class="list-disc pl-5 text-slate-700">
                <For each=move || visible.get()
                     key=|i| i.clone()
                     children=move |i| view! { <li>{i}</li> } />
            </ul>
            <div class="mt-2 flex items-center gap-2">
                <button class="rounded bg-slate-200 px-3 py-1.5"
                        disabled=move || page.get() == 0
                        on:click=move |_| set_page.update(|p| *p -= 1)>
                    "Prev"
                </button>
                <span class="px-2 py-1.5 text-slate-500">
                    "Page " {move || page.get() + 1} " of " {pages}
                </span>
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        disabled=move || page.get() >= pages.get().saturating_sub(1)
                        on:click=move |_| set_page.update(|p| *p += 1)>
                    "Next"
                </button>
            </div>
        </div>
    }
}
