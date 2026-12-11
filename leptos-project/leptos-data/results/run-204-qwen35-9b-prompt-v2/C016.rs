use leptos::prelude::*;

#[component]
pub fn ProfileForm() -> impl IntoView {
  let (first, set_first) = signal(String::new());
  let (last, set_last) = signal(String::new());

  let full_name = move || {
    let f = first.get();
    let l = last.get();
    if !f.is_empty() && !l.is_empty() {
      format!("{} {}", f, l)
    } else {
      String::from("—")
    }
  };

  view! {
    <form class="flex flex-col gap-2" on:submit=|e| e.preventDefault()>
      <input
        class="rounded border border-slate-300 px-3 py-1.5"
        placeholder="First name"
        value=move || first.get()
        on:input=move |ev| set_first(ev.value())
      />
      <input
        class="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Last name"
        value=move || last.get()
        on:input=move |ev| set_last(ev.value())
      />
      <p class="text-slate-700">Full name: {full_name()}</p>
    </form>
  }
}