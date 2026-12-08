use leptos::prelude::*;

#[component]
pub fn Carousel() -> impl IntoView {
    let (index, set_index) = signal(0usize);
    let slides = vec!["Slide 1", "Slide 2", "Slide 3"];
    let n = slides.len();
    let current = move || slides[index.get() % n];

    view! {
        <div class="flex items-center gap-3">
            <button class="rounded bg-slate-200 px-3 py-1.5"
                    on:click=move |_| set_index.update(|i| *i = (*i + n - 1) % n)>
                "Prev"
            </button>
            <p class="w-24 text-center font-medium text-slate-900">{current}</p>
            <button class="rounded bg-slate-900 px-3 py-1.5 text-white"
                    on:click=move |_| set_index.update(|i| *i = (*i + 1) % n)>
                "Next"
            </button>
        </div>
    }
}
