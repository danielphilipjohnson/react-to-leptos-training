use leptos::prelude::*;

#[component]
pub fn FaceRating() -> impl IntoView {
    let (rating, set_rating) = signal(2usize);
    let faces: Vec<(usize, String)> = vec![
        "\u{1F61E}",
        "\u{1F610}",
        "\u{1F642}",
        "\u{1F604}",
        "\u{1F929}",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, f)| (i, f.to_string()))
    .collect();

    view! {
        <div class="flex gap-2">
            <For each=move || faces.clone()
                 key=|f| f.0
                 children=move |(i, f)| view! {
                     <button class=move || if i == rating.get() { "text-3xl ring-2 ring-slate-900 rounded" } else { "text-3xl opacity-50" }
                             on:click=move |_| set_rating.set(i)>
                         {f}
                     </button>
                 } />
        </div>
    }
}
