use leptos::prelude::*;

#[component]
pub fn IntervalTimer() -> impl IntoView {
  let (seconds, set_seconds) = signal(0);
  let (running, set_running) = signal(false);

  let interval_id = use_effect(move || {
    if !running.get() {
      return None;
    }

    Some(use_interval(move || {
      set_seconds(|s| s + 1);
    }, 1000))
  });

  view! {
    <div class="flex items-center gap-2">
      <span class="w-12 text-slate-900">{seconds} "s"</span>
      <button
        class="rounded bg-slate-900 px-3 py-1.5 text-white"
        on:click={move |_| set_running(|r| !r)}
      >
        {if running { "Stop" } else { "Start" }}
      </button>
      <button class="rounded bg-slate-200 px-3 py-1.5" on:click=move |_| set_seconds(0)>
        "Reset"
      </button>
    </div>
  }
}