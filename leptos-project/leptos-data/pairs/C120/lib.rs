use leptos::prelude::*;

#[component]
pub fn StarRatingInput() -> impl IntoView {
    let (rating, set_rating) = signal(0u32);
    let (hovered, set_hovered) = signal(0u32);

    let display = Memo::new(move |_| {
        let h = hovered.get();
        if h > 0 { h } else { rating.get() }
    });
    let label = Memo::new(move |_| {
        let r = rating.get();
        if r == 0 {
            "No rating".to_string()
        } else if r == 1 {
            "1 star".to_string()
        } else {
            format!("{} stars", r)
        }
    });

    let has_rating = Memo::new(move |_| rating.get() > 0);

    view! {
        <div>
            <div class="flex items-center gap-1">
                {(1..=5).map(|n| view! {
                    <button class="text-2xl"
                            on:click=move |_| set_rating.set(n)
                            on:mouseenter=move |_| set_hovered.set(n)
                            on:mouseleave=move |_| set_hovered.set(0)>
                        {move || if n <= display.get() { "★" } else { "☆" }}
                    </button>
                }).collect_view()}
                <span class="ml-2 text-slate-700">{label}</span>
            </div>
            <Show when=move || has_rating.get()>
                <button class="mt-2 rounded bg-slate-200 px-3 py-1.5 text-sm"
                        on:click=move |_| set_rating.set(0)>
                    "Clear"
                </button>
            </Show>
        </div>
    }
}
