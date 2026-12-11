use leptos::prelude::*;

#[component]
pub fn NoteSaver() -> impl IntoView {
  let (draft, set_draft) = signal(String::new());
  let (saved, set_saved) = signal(String::new());

  view! {
    <div>
      <textarea
        class="w-full rounded border border-slate-300 p-2"
        placeholder="Draft note"
        value={draft}
        oninput=move |e| {
          let target = e.target();
          set_draft(move || target.value());
        }
      />
      <button
        class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        onclick=move |_| {
          set_saved(move || draft.get().clone());
        }
      >
        "Save"
      </button>
      {saved.get().is_empty() || view! {
        <p class="mt-2 text-slate-700">
          "Saved: "
          {saved}
        </p>
      }}
    </div>
  }
}