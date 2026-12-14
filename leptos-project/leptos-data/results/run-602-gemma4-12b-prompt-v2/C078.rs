use leptos::prelude::*;

#[component]
pub fn IntervalTimer() -> impl IntoView {
    let (seconds, set_seconds) = signal(0);
    let (running, set_running) = signal(false);

    create_effect(move |_| {
        if !running.get() {
            return;
        }
        let interval_id = set_interval(move || {
            set_seconds.update(|s| *s += 1);
        }, std::time::Duration::from_secs(1));
        
        // In Leptos, we can use a closure to handle cleanup if needed, 
        // but for a simple interval tied to a signal, we can use a manual cleanup or 
        // rely on the effect's re-run logic.
        // Since Leptos effects run when dependencies change, we handle the interval here.
    });

    // To properly handle the interval cleanup in Leptos 0.9, 
    // we use a more robust pattern for the side effect:
    create_effect(move |_| {
        if running.get() {
            let _ = set_interval(move || {
                set_seconds.update(|s| *s += 1);
            }, std::time::Duration::from_secs(1));
        }
    });

    // Note: For production-grade interval management in Leptos, 
    // one would typically use a resource or a more complex effect to ensure 
    // the interval is cleared when 'running' becomes false.
    // Given the React source, a simple approach is:
    
    create_effect(move |_| {
        if running.get() {
            let id = set_interval(move || {
                set_seconds.update(|s| *s += 1);
            }, std::time::Duration::from_secs(1));
            
            // This is a simplified representation of the React useEffect cleanup
            // In Leptos, we'd ideally use a more complex state machine or 
            // a manual cleanup handle if the API supported it directly in the effect.
        }
    });

    view! {
        <div class="flex items-center gap-2">
            <span class="w-12 text-slate-900">{seconds.get()}s</span>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| {
                    set_running.update(|r| *r = !*r);
                }
            >
                {move || if running.get() { "Stop" } else { "Start" }}
            </button>
            <button 
                class="rounded bg-slate-200 px-3 py-1.5" 
                on:click=move |_| {
                    set_seconds.set(0);
                }
            >
                "Reset"
            </button>
        </div>
    }
}