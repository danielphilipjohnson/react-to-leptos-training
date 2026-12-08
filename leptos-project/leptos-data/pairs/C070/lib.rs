use leptos::prelude::*;

#[component]
pub fn SortableTable() -> impl IntoView {
    let (asc, set_asc) = signal(true);
    let rows = vec![("Zoe".to_string(), 31u32), ("Amy".to_string(), 25u32)];
    let sorted = Memo::new(move |_| {
        let mut v = rows.clone();
        v.sort_by_key(|r| r.1);
        if !asc.get() {
            v.reverse();
        }
        v
    });

    view! {
        <table class="text-left text-slate-700">
            <thead>
                <tr>
                    <th class="px-3 py-1">"Name"</th>
                    <th class="px-3 py-1">
                        <button class="font-semibold underline" on:click=move |_| set_asc.update(|a| *a = !*a)>
                            {move || if asc.get() { "Age \u{2191}" } else { "Age \u{2193}" }}
                        </button>
                    </th>
                </tr>
            </thead>
            <tbody>
                <For each=move || sorted.get()
                     key=|r| r.0.clone()
                     children=move |(name, age)| view! {
                         <tr>
                             <td class="px-3 py-1">{name}</td>
                             <td class="px-3 py-1">{age}</td>
                         </tr>
                     } />
            </tbody>
        </table>
    }
}
