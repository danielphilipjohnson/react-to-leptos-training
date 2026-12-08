use leptos::prelude::*;

#[component]
pub fn InlineRename() -> impl IntoView {
    let (name, set_name) = signal("Untitled".to_string());
    let (editing, set_editing) = signal(false);
    let (draft, set_draft) = signal(String::new());

    view! {
        <div>
            <Show when=move || editing.get()
                  fallback=move || {
                      let n = name.clone();
                      view! {
                          <span>
                              <span class="font-medium text-slate-900">{n.clone()}</span>
                              <button class="ml-2 text-slate-500 underline"
                                      on:click=move |_| {
                                          set_draft.set(name.get());
                                          set_editing.set(true);
                                      }>
                                  "Rename"
                              </button>
                          </span>
                      }
                  }>
                <span>
                    <input class="rounded border border-slate-300 px-2 py-1"
                           prop:value=move || draft.get()
                           on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                    <button class="ml-2 rounded bg-slate-900 px-2 py-1 text-white"
                            on:click=move |_| {
                                let d = draft.get().trim().to_string();
                                if !d.is_empty() {
                                    set_name.set(d);
                                }
                                set_editing.set(false);
                            }>
                        "Save"
                    </button>
                </span>
            </Show>
        </div>
    }
}
