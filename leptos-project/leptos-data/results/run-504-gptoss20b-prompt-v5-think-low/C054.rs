use leptos::prelude::*;

#[component]
pub fn EffectDeps() -> impl IntoView {
    let (count, set_count) = signal(1);
    let (last_doubled, set_last_doubled) = signal(2);
    let count_clone = count.clone();
    let set_last_doubled_clone = set_last_doubled.clone();
    Effect::new(move |_| {
        set_last_doubled_clone.set(count_clone.get() * 2);
    });
    view! {
        <div>
            <button
                class="rounded bg-slate-900 px-3 py-1.5 text-white"
                on:click=move |_| set_count.update(|c| *c += 1)
            >
                {count}
            </button>
            <p class="mt-2 text-slate-700">
                "Last doubled: " {last_doubled}
            </p>
        </div>
    }
}