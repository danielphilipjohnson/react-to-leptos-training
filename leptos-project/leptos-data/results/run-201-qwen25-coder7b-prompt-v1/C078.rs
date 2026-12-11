```rust
use leptos::*;

#[component]
fn IntervalTimer() -> impl IntoView {
    let (seconds, set_seconds) = create_signal(0);
    let (running, set_running) = create_signal(false);

    create_effect(move |_| {
        if !running.get() {
            return;
        }
        let id = spawn_local(move || {
            loop {
                sleep(Duration::from_secs(1)).await;
                set_seconds.update(|s| *s += 1);
            }
        });
        on_cleanup(move || id.cancel());
    });

    view! {
        <div class="flex items-center gap-2">
            <span class="w-12 text-slate-900">{move || format!("{}s", seconds.get())}</span>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_running.update(|r| *r = !*r)
            >
                {move || if running.get() { "Stop" } else { "Start" }}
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
```