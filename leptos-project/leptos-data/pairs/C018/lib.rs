use leptos::prelude::*;

#[component]
pub fn LikeButton() -> impl IntoView {
    let (liked, set_liked) = signal(false);
    let (likes, set_likes) = signal(12);

    view! {
        <button class=move || if liked.get() { "rounded bg-rose-600 px-3 py-1.5 text-white" } else { "rounded bg-slate-200 px-3 py-1.5 text-slate-900" }
                on:click=move |_| {
                    let next = !liked.get();
                    set_liked.set(next);
                    set_likes.update(|n| if next { *n += 1 } else { *n -= 1 });
                }>
            {move || if liked.get() { "\u{2665} " } else { "\u{2661} " }} {likes}
        </button>
    }
}
