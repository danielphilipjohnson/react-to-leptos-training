use leptos::prelude::*;

#[component]
pub fn TransferList() -> impl IntoView {
    let (left, set_left) = signal(vec!["a".to_string(), "b".to_string(), "c".to_string()]);
    let (right, set_right) = signal(Vec::<String>::new());

    view! {
        <div class="flex gap-4">
            <ul class="list-disc pl-5">
                <For each=move || left.get()
                     key=|i| i.clone()
                     children=move |i| {
                         let item = i.clone();
                         view! {
                             <li>
                                 {i}
                                 <button class="ml-2 text-slate-900 underline"
                                         on:click=move |_| {
                                             set_left.update(|l| l.retain(|x| *x != item));
                                             set_right.update(|r| r.push(item.clone()));
                                         }>
                                     "\u{2192}"
                                 </button>
                             </li>
                         }
                     } />
            </ul>
            <ul class="list-disc pl-5">
                <For each=move || right.get()
                     key=|i| i.clone()
                     children=move |i| {
                         let item = i.clone();
                         view! {
                             <li>
                                 <button class="mr-2 text-slate-900 underline"
                                         on:click=move |_| {
                                             set_right.update(|r| r.retain(|x| *x != item));
                                             set_left.update(|l| l.push(item.clone()));
                                         }>
                                     "\u{2190}"
                                 </button>
                                 {i}
                             </li>
                         }
                     } />
            </ul>
        </div>
    }
}
