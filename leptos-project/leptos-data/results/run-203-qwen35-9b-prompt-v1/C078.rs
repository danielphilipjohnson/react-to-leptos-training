use_effective_pathname!();
use_navigator!();

#[component]
pub fn IntervalTimer() -> impl IntoView {
    let seconds = create_signal(0);
    let running = create_signal(false);

    use_effect(move || {
        let prev_running = running.read();
        if !prev_running {
            return;
        }

        let interval_id = setInterval(move || {
            let mut s = seconds.write();
            *s += 1;
        }, 1000);

        Some(interval_id)
    }, (running.clone()));

    view! {
        div {
            class: "flex items-center gap-2",
            span {
                class: "w-12 text-slate-900",
                format_seconds(&seconds),
                "s"
            },
            button {
                class: "rounded bg-slate-900 px-3 py-1.5 text-white",
                on_click: move |_| {
                    let mut r = running.write();
                    *r = !*r;
                },
                if running() {
                    "Stop"
                } else {
                    "Start"
                }
            },
            button {
                class: "rounded bg-slate-200 px-3 py-1.5",
                on_click: move |_| {
                    let mut s = seconds.write();
                    *s = 0;
                },
                "Reset"
            }
        }
    }
}

fn format_seconds(s: &Signal<i32>) -> impl IntoView {
    view! {
        span {
            class: "w-12 text-slate-900",
            move || s()
        }
    }
}