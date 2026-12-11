use leptos::prelude::*;

const links = ["Home", "About", "Contact"];

#[component]
pub fn NavBar() -> impl IntoView {
  let (active, set_active) = signal("Home");

  view! {
    <nav class="flex gap-4 border-b border-slate-200 pb-2">
      {links.iter().map(|l| {
        let is_active = move || active() == *l;
        let button_class = move || {
          if is_active() {
            "font-semibold text-slate-900 underline"
          } else {
            "text-slate-500"
          }
        };

        view! {
          <button
            class=button_class()
            on:click={move |_| set_active(l.to_string())}
          >
            {l}
          </button>
        }
      })}
    </nav>
  }
}