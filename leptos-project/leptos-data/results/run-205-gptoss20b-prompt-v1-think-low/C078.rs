use leptos::*;

#[component]
pub fn IntervalTimer(cx: Scope) -> impl IntoView {
    let (seconds, set_seconds) = create_signal(cx, 0u32);
    let (running, set_running) = create_signal(cx, false);

    create_effect(cx, move |_| {
        if !running() {
            return;
        }
        let id = set_interval(
            cx,
            move || {
                set_seconds.update(|s| *s += 1);
            },
            Duration::from_secs(1),
        );
        move || {
            clear_interval(id);
        }
    });

    view! { cx,
        <div class="flex items-center gap-2">
            <span class="w-12 text-slate-900">{move || format!("{}s", seconds())}</span>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_running.update(|r| *r = !*r)
            >
                {move || if running() { "Stop" } else { "Start" }}
            </button>
            <button
                class="rounded bg-slate-200 px-3 py-1.5"
                on:click=move |_| set_seconds.set(0)
            >
                "Reset"
            </button>
        </div>
    }
}