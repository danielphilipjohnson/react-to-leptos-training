use leptos::prelude::*;

#[component]
pub fn PaginatedList() -> impl IntoView {
    let (page, set_page) = signal(0usize);
    let items: Vec<String> = (1..=23).map(|i| format!("Item {i}")).collect();
    let per = 5usize;
    let pages = items.len().div_ceil(per);
    let visible = Memo::new(move |_| {
        let p = page.get();
        items[p * per..(p * per + per).min(items.len())].to_vec()
    });

    view! {
        <div>
            <ul class="list-disc pl-5 text-slate-700">
                <For each=move || visible.get()
                     key=|i| i.clone()
                     children=move |i| view! { <li>{i}</li> } />
            </ul>
            <div class="mt-2 flex gap-2">
                <button class="rounded bg-slate-200 px-3 py-1.5"
                        disabled=move || page.get() == 0
                        on:click=move |_| set_page.update(|p| *p -= 1)>
                    "Prev"
                </button>
                <span class="px-2 py-1.5 text-slate-500">{page} "+1/" {pages}</span>
                <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                        disabled=move || page.get() >= pages - 1
                        on:click=move |_| set_page.update(|p| *p += 1)>
                    "Next"
                </button>
            </div>
        </div>
    }
}
