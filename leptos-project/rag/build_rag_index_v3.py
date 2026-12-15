#!/usr/bin/env python3
"""Build RAG index v3 = v2 + gate-verified editable-list exemplar (C049-class).

run-806 (15/20) leaves C049 (EditableList, E0525): a For row value captured by
multiple inner move closures inside <Show>/handlers. The exemplar shows the
Copy-capture pattern: key by id, read row text from the signal reactively.
Cargo-check verified against leptos 0.9.0-rc2 before indexing.

Writes leptos-data/rag/index-v3.json + manifest-v3.json.
"""
import argparse
from pathlib import Path

from build_rag_index import DATA
from build_rag_index_v1 import collect_docs, feature_tags, write_index
from build_rag_index_v2 import exemplar_docs as v2_exemplars

OUT = DATA / "rag" / "index-v3.json"

EX_EDITABLE_LIST = """Ownership exemplar (E0525 editable list rows): inside a <For> children closure, never let an
inner `move` closure (on:click, Show fallback) capture the row's non-Copy value - a `move` closure
captures by value even if it only clones, which makes the row closure FnOnce. Key the row by its
Copy id and read the row text reactively from the signal instead, so every closure captures only
Copy values. cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn EditableListExample() -> impl IntoView {
    let (items, set_items) = signal(vec![(0u32, "Alpha".to_string()), (1u32, "Beta".to_string())]);
    let (editing, set_editing) = signal(None::<u32>);
    let (draft, set_draft) = signal(String::new());
    view! {
        <ul>
            <For each=move || items.get()
                 key=|t| t.0
                 children=move |(id, _text)| {
                     view! {
                         <li>
                             <Show when=move || editing.get() == Some(id)
                                   fallback=move || view! { {move || items.with(|v| v.iter().find(|t| t.0 == id).map(|t| t.1.clone()).unwrap_or_default())} }.into_any()>
                                 <span>
                                     <input prop:value=move || draft.get()
                                            on:input=move |ev| set_draft.set(event_target_value(&ev)) />
                                     <button on:click=move |_| {
                                         let d = draft.get();
                                         set_items.update(|v| {
                                             for it in v.iter_mut() {
                                                 if it.0 == id { it.1 = d.clone(); }
                                             }
                                         });
                                         set_editing.set(None);
                                     }>"Save"</button>
                                 </span>
                             </Show>
                             <Show when=move || editing.get() != Some(id)
                                   fallback=move || view! {}.into_any()>
                                 <span>
                                     {move || items.with(|v| v.iter().find(|t| t.0 == id).map(|t| t.1.clone()).unwrap_or_default())}
                                     <button on:click=move |_| {
                                         let cur = items.with(|v| v.iter().find(|t| t.0 == id).map(|t| t.1.clone()).unwrap_or_default());
                                         set_editing.set(Some(id));
                                         set_draft.set(cur);
                                     }>"Edit"</button>
                                 </span>
                             </Show>
                         </li>
                     }
                 } />
        </ul>
    }
}
```"""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(OUT))
    args = ap.parse_args()
    docs, heldout, n_pairs = collect_docs()
    docs.extend(v2_exemplars())
    tags = sorted({"exemplar", "ownership", "list-closures", "event", "conditional"} | set(feature_tags(EX_EDITABLE_LIST)))
    docs.append({"source": "exemplar", "kind": "exemplar", "pair_id": None,
                 "guard_id": "ex-editable-list",
                 "title": "Editable list row: key by id, read text from signal (no FnOnce)",
                 "tier": None, "tags": tags, "text": EX_EDITABLE_LIST})
    write_index(docs, "v3", args.out, heldout, n_pairs,
                manifest_extra={"exemplars": ["ex-for-row-multi-closure", "ex-memo-vec-len",
                                              "ex-update-no-shadow", "ex-editable-list"]})


if __name__ == "__main__":
    main()
