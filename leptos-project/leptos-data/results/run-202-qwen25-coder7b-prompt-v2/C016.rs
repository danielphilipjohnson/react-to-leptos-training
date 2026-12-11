use leptos::prelude::*;

#[component]
pub fn ProfileForm() -> impl IntoView {
  let (first, set_first) = signal("");
  let (last, set_last) = signal("");

  let full_name = move || [first.get(), last.get()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" ");

  view! {
    <form class="flex flex-col gap-2" on:submit=|e| e.prevent_default() {
      view! {}
    }>
      <input
        class="rounded border border-slate-300 px-3 py-1.5"
        placeholder="First name"
        value=first.get()
        on:input=move |e| set_first.set(e.target.value())
      />
      <input
        class="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Last name"
        value=last.get()
        on:input=move |e| set_last.set(e.target.value())
      />
      <p class="text-slate-700">Full name: {full_name() || "—"}</p>
    </form>
  }
}