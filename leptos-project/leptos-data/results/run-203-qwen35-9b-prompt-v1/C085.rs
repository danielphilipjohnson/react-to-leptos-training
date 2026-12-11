use :: { create_signal, create_memo, create_effect, move_fn };
use leptos::*;

#[component]
pub fn FilterSortCount() -> impl IntoView {
    let items = vec!["Banana", "apple", "Cherry", "date"];
    let query = create_signal(String::new());
    let asc = create_signal(true);

    let visible = create_memo(move |_| {
        let q = query().get();
        let a = asc().get();
        items
            .iter()
            .filter(|i| i.to_lowercase().contains(&q.to_lowercase()))
            .map(String::from)
            .sorted_by(|a, b| {
                if a == b {
                    std::cmp::Ordering::Equal
                } else if a < b {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            })
    });

    view! {
        div class="flex gap-2" {
            input! [
                r#"class="rounded border border-slate-300 px-3 py-1.5""#,
                placeholder := "Filter",
                value := move_fn(move |_| query().get()),
                on_input=move |e| {
                    let val = e.value();
                    query.set(val);
                }
            ],
            button class="rounded bg-slate-900 px-3 py-1.5 text-white" {
                move_fn(move |_| asc().get())
            },
        }
        p class="mt-2 text-sm text-slate-500" {
            format!("{} of {}", visible().len(), items.len())
        },
        ul class="list-disc pl-5 text-slate-700" {
            for visible() |i| {
                li key=i { i }
            }
        }
    }
}