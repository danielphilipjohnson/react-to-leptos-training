use leptos::prelude::*;

#[component]
pub fn StepDots() -> impl IntoView {
    let (step, set_step) = signal(0usize);
    let total = 4usize;
    let dots = (0..total).collect::<Vec<usize>>();

    view! {
        <div>
            <div class="flex gap-2">
                <For each=move || dots.clone()
                     key=|i| *i
                     children=move |i| view! {
                         <span class=move || if i <= step.get() { "h-3 w-3 rounded-full bg-slate-900" } else { "h-3 w-3 rounded-full bg-slate-300" } />
                     } />
            </div>
            <button class="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
                    disabled=move || step.get() >= total - 1
                    on:click=move |_| set_step.update(|s| *s += 1)>
                "Next step"
            </button>
        </div>
    }
}
