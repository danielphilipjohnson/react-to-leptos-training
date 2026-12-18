use leptos::prelude::*;

#[component]
fn RenderList(
    items: Vec<String>,
    render_item: Callback<(String, usize), AnyView>,
) -> impl IntoView {
    view! {
        <ul class="mt-2 list-disc pl-5">
            {items.iter().enumerate().map(|(i, it)| {
                let ri = render_item.clone();
                let item = it.clone();
                view! { <li>{ri.run((item, i))}</li> }
            }).collect_view()}
        </ul>
    }
}

#[component]
pub fn RenderPropList() -> impl IntoView {
    let (bold, set_bold) = signal(false);
    let items = vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()];

    let render_item = Callback::new(move |(item, idx): (String, usize)| {
        view! {
            <span class=move || if bold.get() {
                "font-bold text-slate-900"
            } else {
                "text-slate-700"
            }>
                {idx + 1} ". " {item}
            </span>
        }.into_any()
    });

    view! {
        <div>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_bold.update(|b| *b = !*b)>
                "Toggle bold"
            </button>
            <RenderList items=items render_item=render_item />
        </div>
    }
}
