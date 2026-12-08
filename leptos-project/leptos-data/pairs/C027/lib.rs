use leptos::prelude::*;

#[component]
pub fn StarRating() -> impl IntoView {
    let (rating, set_rating) = signal(0usize);
    let stars = vec![1usize, 2, 3, 4, 5];

    view! {
        <div class="flex gap-1">
            <For each=move || stars.clone()
                 key=|s| *s
                 children=move |s| view! {
                     <button class="text-2xl" on:click=move |_| set_rating.set(s)>
                         {move || if rating.get() >= s { "\u{2605}" } else { "\u{2606}" }}
                     </button>
                 } />
        </div>
    }
}
