use leptos::prelude::*;

#[component]
pub fn EditableTable() -> impl IntoView {
    let (rows, set_rows) = signal(vec![(0u32, "Alpha".to_string()), (1u32, "Beta".to_string())]);
    let (editing, set_editing) = signal(None::<u32>);

    view! {
        <table class="text-left text-slate-700">
            <tbody>
                <For each=move || rows.get()
                     key=|r| r.0
                     children=move |(id, name)| {
                         let name_view = name.clone();
                         view! {
                             <tr>
                                 <td class="px-3 py-1">
                                     <Show when=move || editing.get() == Some(id)
                                           fallback=move || view! { {name_view.clone()} }.into_any()>
                                         {view! {
                                             <input class="rounded border border-slate-300 px-2 py-1"
                                                    prop:value=move || rows.with(|rs| rs.iter().find(|r| r.0 == id).map(|r| r.1.clone()).unwrap_or_default())
                                                    on:input=move |ev| {
                                                        let v = event_target_value(&ev);
                                                        set_rows.update(|v2| {
                                                            for r in v2.iter_mut() {
                                                                if r.0 == id { r.1 = v.clone(); }
                                                            }
                                                        });
                                                    } />
                                         }.into_any()}
                                     </Show>
                                 </td>
                                 <td class="px-3 py-1">
                                     <button class="text-slate-500 underline"
                                             on:click=move |_| set_editing.update(|e| *e = if *e == Some(id) { None } else { Some(id) })>
                                         {move || if editing.get() == Some(id) { "Done" } else { "Edit" }}
                                     </button>
                                 </td>
                             </tr>
                         }
                     } />
            </tbody>
        </table>
    }
}
