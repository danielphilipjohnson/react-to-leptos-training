use leptos::prelude::*;

#[component]
pub fn PreviousValue() -> impl IntoView {
    let (value, set_value) = signal(0i32);
    let (previous, set_previous) = signal(0i32);

    Effect::new(move |prev: Option<i32>| {
        let v = value.get();
        if let Some(p) = prev {
            set_previous.set(p);
        }
        v
    });

    view! {
        <div>
            <p class="text-slate-700">"Current: " {value}</p>
            <p class="text-slate-500">"Previous: " {previous}</p>
            <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_value.update(|v| *v += 1)>
                "Increment"
            </button>
        </div>
    }
}
