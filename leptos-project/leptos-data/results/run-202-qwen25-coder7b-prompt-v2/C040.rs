use leptos::prelude::*;

#[component]
pub fn NoteSaver() -> impl IntoView {
  let (draft, set_draft) = signal("");
  let (saved, set_saved) = signal("");

  view! {
    <div>
      <textarea
        class="w-full rounded border border-slate-300 p-2"
        placeholder="Draft note"
        value=move || draft.get()
        on:input=move |ev| {
          let new_value = event_target_value(&ev);
          set_draft.set(new_value);
        }
      />
      <button
        class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        on:click=move |_| {
          set_saved.set(draft.get());
        }
      >
        Save
      </button>
      {move || if saved.get().is_empty() {
        view! { <p class="mt-2 text-slate-700">"Saved: {saved.get()}"</p> }
      } else {
        view! { <></> }
      }}
    </div>
  }
}