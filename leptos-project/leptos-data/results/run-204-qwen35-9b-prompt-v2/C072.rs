use leptos::prelude::*;

#[component]
pub fn ThemeProvider() -> impl IntoView {
  let (dark, set_dark) = signal(false);

  view! {
    <div class=match dark {
      |d| if d { "bg-slate-900 p-4 text-white" } else { "bg-white p-4 text-slate-900" },
    }>
      <ThemedButton />
    </div>
  }
}

#[component]
pub fn ThemedButton() -> impl IntoView {
  let dark = use_context::<ThemeContext>().expect("ThemeContext is missing");

  view! {
    <button
      class="rounded border border-current px-3 py-1.5"
      on:click=move |_| {
        dark.toggle();
      }
    >
      {match dark.dark {
        |d| if d { "Light mode" } else { "Dark mode" },
      }}
    </button>
  }
}

#[component]
pub fn ThemeContextProvider(
  children: Element,
) -> impl IntoView {
  let (dark, set_dark) = signal(false);

  let toggle = move |_| {
    set_dark.update(|d| *d = !*d);
  };

  view! {
    <ThemeContext value=move || {
      ThemeContextValue {
        dark: *dark.get(),
        toggle,
      }
    }>
      {children}
    </ThemeContext>
  }
}

#[derive(Clone)]
struct ThemeContextValue {
  pub dark: bool,
  pub toggle: Fn(()) -> (),
}