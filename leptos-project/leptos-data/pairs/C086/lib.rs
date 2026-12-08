use leptos::prelude::*;

#[component]
pub fn DynamicFormRows() -> impl IntoView {
    let (rows, set_rows) = signal(vec![(0u32, String::new())]);
    let (next_id, set_next_id) = signal(1u32);

    view! {
        <div class="flex flex-col gap-2">
            <For each=move || rows.get()
                 key=|r| r.0
                 children=move |(id, val)| view! {
                     <div class="flex gap-2">
                         <input class="rounded border border-slate-300 px-3 py-1.5"
                                prop:value=move || val.clone()
                                on:input=move |ev| {
                                    let v = event_target_value(&ev);
                                    set_rows.update(|rs| {
                                        for r in rs.iter_mut() {
                                            if r.0 == id { r.1 = v.clone(); }
                                        }
                                    });
                                } />
                         <button class="rounded bg-red-100 px-2 py-1 text-red-700"
                                 on:click=move |_| set_rows.update(|rs| rs.retain(|r| r.0 != id))>
                             "x"
                         </button>
                     </div>
                 } />
            <button class="w-fit rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| {
                        let id = next_id.get();
                        set_next_id.update(|n| *n += 1);
                        set_rows.update(|rs| rs.push((id, String::new())));
                    }>
                "Add row"
            </button>
        </div>
    }
}
