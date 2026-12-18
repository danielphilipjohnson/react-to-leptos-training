use leptos::prelude::*;

#[derive(Clone)]
struct TreeNode {
    name: String,
    children: Vec<TreeNode>,
}

#[component]
fn Node(node: TreeNode, depth: usize) -> AnyView {
    let (open, set_open) = signal(true);
    let has_children = !node.children.is_empty();

    view! {
        <div style:margin-left=move || format!("{}px", depth * 16)>
            <div class="flex items-center gap-1">
                <Show when=move || has_children>
                    <button class="w-5 text-slate-500"
                            on:click=move |_| set_open.update(|o| *o = !*o)>
                        {move || if open.get() { "▾" } else { "▸" }}
                    </button>
                </Show>
                <span class="text-slate-700">{node.name.clone()}</span>
            </div>
            <Show when=move || has_children && open.get()>
                {node.children.clone().into_iter().map(|c| {
                    view! { <Node node=c depth=depth + 1 /> }
                }).collect_view()}
            </Show>
        </div>
    }.into_any()
}

#[component]
pub fn RecursiveTree() -> impl IntoView {
    let tree = TreeNode {
        name: "src".to_string(),
        children: vec![
            TreeNode {
                name: "components".to_string(),
                children: vec![
                    TreeNode { name: "Button.tsx".to_string(), children: vec![] },
                    TreeNode { name: "Card.tsx".to_string(), children: vec![] },
                ],
            },
            TreeNode { name: "App.tsx".to_string(), children: vec![] },
        ],
    };

    view! { <Node node=tree depth=0 /> }
}
