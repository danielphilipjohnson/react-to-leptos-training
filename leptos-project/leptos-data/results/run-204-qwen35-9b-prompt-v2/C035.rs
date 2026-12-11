use leptos::*;

#[component]
pub fn TitleGreeting(name: String, formal: bool) -> impl IntoView {
  view! {
    <div>
      {if formal {
        view! {
          <h1 class="text-xl font-semibold text-slate-900">
            "Good day, "
            {name}
            "."
          </h1>
        }
      } else {
        view! {
          <p class="text-slate-700">
            "Hey "
            {name}
            "!"
          </p>
        }
      }}
    </div>
  }
}