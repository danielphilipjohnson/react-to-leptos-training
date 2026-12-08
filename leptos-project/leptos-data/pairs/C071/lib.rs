use leptos::prelude::*;

#[derive(Clone)]
struct Comment {
    text: String,
    replies: Vec<Comment>,
}

#[component]
fn CommentView(comment: Comment, depth: usize) -> AnyView {
    view! {
        <div style:margin-left=move || format!("{}px", depth * 16)>
            <p class="text-slate-700">{comment.text.clone()}</p>
            <For each=move || comment.replies.clone()
                 key=|r| r.text.clone()
                 children=move |r| view! { <CommentView comment=r depth=depth + 1 /> } />
        </div>
    }
    .into_any()
}

#[component]
pub fn NestedComments() -> impl IntoView {
    let data = Comment {
        text: "Top".to_string(),
        replies: vec![
            Comment {
                text: "Reply A".to_string(),
                replies: vec![Comment { text: "Nested".to_string(), replies: vec![] }],
            },
            Comment { text: "Reply B".to_string(), replies: vec![] },
        ],
    };

    view! { <CommentView comment=data depth=0 /> }
}
