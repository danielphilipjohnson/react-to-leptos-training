#!/usr/bin/env python3
"""Build RAG index v2 = v1 + gate-verified ownership exemplars (issue #34).

run-503's remaining failures are ownership/closure errors (E0382 x3: C037,
C041, C085; E0525 x1: C049) - all one pattern: a value used in more than one
`move` closure must be cloned per closure. v2 adds three `exemplar` docs whose
code is cargo-check verified against leptos 0.9.0-rc2 (same gate as goldens).

Writes leptos-data/rag/index-v2.json + manifest-v2.json. v0/v1 files untouched.
"""
import argparse
from pathlib import Path

from build_rag_index import DATA
from build_rag_index_v1 import collect_docs, feature_tags, write_index

OUT = DATA / "rag" / "index-v2.json"

EX_FOR_ROW = """Ownership exemplar (E0382 multi-closure capture, list rows): when a <For> row value is used in
several places (class closure, event handler, and the label), clone it once per use inside the
children closure. cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn NavListExample() -> impl IntoView {
    let links = vec!["Home".to_string(), "About".to_string(), "Contact".to_string()];
    let (active, set_active) = signal(String::from("Home"));
    view! {
        <nav>
            <For each=move || links.clone()
                 key=|l| l.clone()
                 children=move |l| {
                     let label = l.clone();
                     let for_class = l.clone();
                     let for_click = l.clone();
                     view! {
                         <button class=move || if for_class == active.get() { "font-bold" } else { "font-normal" }
                                 on:click=move |_| set_active.set(for_click.clone())>
                             {label}
                         </button>
                     }
                 } />
        </nav>
    }
}
```"""

EX_MEMO_LEN = """Ownership exemplar (E0382 Vec moved into Memo but used in the view): hoist any derived value
(e.g. `let total = items.len();`) BEFORE the `move` closure takes ownership, or clone inside the
closure. cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn FilteredCountExample() -> impl IntoView {
    let items = vec!["Banana".to_string(), "apple".to_string(), "Cherry".to_string()];
    let total = items.len();
    let (query, set_query) = signal(String::new());
    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        items.iter().filter(|i| i.to_lowercase().contains(&q)).cloned().collect::<Vec<_>>()
    });
    view! {
        <div>
            <input prop:value=move || query.get() on:input=move |ev| set_query.set(event_target_value(&ev)) />
            <p>{total}" total, "{move || visible.get().len()}" shown"</p>
            <ul>
                <For each=move || visible.get() key=|i| i.clone() children=move |i| view! { <li>{i}</li> } />
            </ul>
        </div>
    }
}
```"""

EX_PUSH_SHADOW = """Ownership exemplar (Fn-safe update + no closure-param shadowing, E0525/E0308): in
`set_items.update(|list| list.push(v))` the closure parameter must NOT reuse the outer name `v`;
clone captured values inside Fn handlers (`set_x.set(y.clone())`). cargo-check verified against
leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn AddItemExample() -> impl IntoView {
    let (items, set_items) = signal(vec![1i32, 2, 3]);
    let (text, set_text) = signal(String::new());
    view! {
        <div>
            <input prop:value=move || text.get() on:input=move |ev| set_text.set(event_target_value(&ev)) />
            <button on:click=move |_| {
                if let Ok(v) = text.get().trim().parse::<i32>() {
                    set_items.update(|list| list.push(v));
                }
                set_text.set(String::new());
            }>"Add"</button>
            <p>{move || items.get().iter().sum::<i32>()}</p>
        </div>
    }
}
```"""

EXEMPLARS = [
    {"exemplar_id": "ex-for-row-multi-closure", "title": "For row value used in class + on:click + label",
     "tags": ["exemplar", "ownership", "list-closures", "event"], "text": EX_FOR_ROW},
    {"exemplar_id": "ex-memo-vec-len", "title": "Vec moved into Memo, len hoisted for the view",
     "tags": ["exemplar", "ownership", "memo", "list-closures", "input/form"], "text": EX_MEMO_LEN},
    {"exemplar_id": "ex-update-no-shadow", "title": "update() closure param must not shadow outer variable",
     "tags": ["exemplar", "ownership", "event", "input/form"], "text": EX_PUSH_SHADOW},
]


def exemplar_docs():
    docs = []
    for ex in EXEMPLARS:
        tags = sorted(set(ex["tags"]) | set(feature_tags(ex["text"])))
        docs.append({"source": "exemplar", "kind": "exemplar", "pair_id": None,
                     "guard_id": ex["exemplar_id"], "title": ex["title"], "tier": None,
                     "tags": tags, "text": ex["text"]})
    return docs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(OUT))
    args = ap.parse_args()
    docs, heldout, n_pairs = collect_docs()
    docs.extend(exemplar_docs())
    write_index(docs, "v2", args.out, heldout, n_pairs,
                manifest_extra={"exemplars": [e["exemplar_id"] for e in EXEMPLARS]})


if __name__ == "__main__":
    main()
