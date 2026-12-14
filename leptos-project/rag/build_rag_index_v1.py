#!/usr/bin/env python3
"""Build RAG index v1 from Leptos book chunks + the 80 train pairs.

Improvements over v0 (issue #21):
- Book chunks that teach external crates (gloo, wasm_bindgen, reqwest, ...)
  are annotated with a warning and tagged `external-crate` so retrieval can
  deprioritize them. The grading crate only has leptos + web-sys(Storage).
- New `error-guard` chunks: one per observed compiler failure category
  (E0525 FnOnce, E0382 moved value, E0308 if/else types, variable shadowing,
  external-crate async). Every embedded code example is cargo-check verified
  against leptos 0.9.0-rc2 before being written into the index.
- Feature tags on every doc (ownership, list-closures, async/resource,
  context, timer, input/form, conditional, memo, event, checkbox) to drive
  feature-aware reranking in retrieve_v1.py.
- Held-out pairs are never indexed (asserted at build time).

Writes leptos-data/rag/index-v1.json + manifest-v1.json. v0 files are untouched.
"""
import argparse
import json
import re
from pathlib import Path

from build_rag_index import (
    BOOK_DIR,
    DATA,
    PAIRS_DIR,
    build_vectors,
    chunk_book_markdown,
    guard_doc,
)

OUT = DATA / "rag" / "index-v1.json"

EXTERNAL_CRATE_RE = re.compile(
    r"\b(gloo\w*|wasm_bindgen|reqwest|js_sys|web_sys|serde_json|chrono|rand)\b::|\buse\s+(gloo\w*|wasm_bindgen|reqwest|js_sys)\b",
    re.I,
)
EXTERNAL_CRATE_ANNOTATION = (
    "[EXTERNAL CRATE EXAMPLE - the grading crate does NOT include this crate; "
    "do not copy `use` lines or calls from this chunk. For 0.9.0-rc2 use the "
    "pinned patterns in the error-guard chunks and verified train-pair goldens "
    "(e.g. AsyncDerived::new_unsync + spawn_local for async, set_interval/"
    "set_timeout from leptos::prelude for timers).]\n\n"
)

FEATURE_RULES = [
    ("ownership", re.compile(r"\bclone\b|\bmove\b|borrow|owned|captur", re.I)),
    ("list-closures", re.compile(r"\bFor\b|\.map\(|for_each|key=|children=|iteration|\.iter\(\)", re.I)),
    ("async/resource", re.compile(r"async|await|Resource|AsyncDerived|spawn_local|fetch", re.I)),
    ("context", re.compile(r"context|provide_context|use_context|Provider", re.I)),
    ("timer", re.compile(r"set_interval|set_timeout|interval|timeout|Duration|timer", re.I)),
    ("input/form", re.compile(r"<input|<textarea|on:input|on:change|onChange|prop:value|event_target_value|form", re.I)),
    ("conditional", re.compile(r"\bShow\b|if |else|ternary|&&|\? ", re.I)),
    ("memo", re.compile(r"\bMemo\b|useMemo|derived|create_memo", re.I)),
    ("event", re.compile(r"on:click|onClick|on:submit|event handler", re.I)),
    ("checkbox", re.compile(r"checkbox|event_target_checked|checked", re.I)),
]

GUARD_FN_ONCE = """Compiler-error guard (E0525): closure implements only FnOnce but must be Fn (For children/each, event handlers, Memo/Effect).

Cause: a `move` closure captures a variable and moves it into an inner closure or passes it by value, so it can run only once.
Fix: clone what the inner closure needs, and clone again inside the repeated (Fn) handler.

cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn GuardFnOnce() -> impl IntoView {
    let links = vec!["Home".to_string(), "About".to_string()];
    let (active, set_active) = signal(String::new());
    view! {
        <For each=move || links.clone()
             key=|l| l.clone()
             children=move |l| {
                 let label = l.clone();
                 let action = l.clone();
                 view! {
                     <button on:click=move |_| set_active.set(action.clone())>{label}</button>
                 }
             } />
    }
}
```"""

GUARD_MOVED = """Compiler-error guard (E0382): use/borrow of moved value.

Cause: a `move` closure (Memo::new, Effect::new, For each) takes ownership of a variable that is also used later in the view.
Fix: hoist derived values (e.g. `let n = items.len();`) or clone before the `move` closure runs.

cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn GuardMoved() -> impl IntoView {
    let items = vec!["a".to_string(), "b".to_string()];
    let item_count = items.len();
    let visible = Memo::new(move |_| items.clone());
    view! { <p>{item_count}" of "{move || visible.get().len()}</p> }
}
```"""

GUARD_IF_ELSE = """Compiler-error guard (E0308): `if` and `else` have incompatible types.

Cause: the two branches return different types (e.g. `&str` vs `String`, or `()` vs a view).
Fix: make both branches the same type - call `.to_string()` / `.into_view()` on the literal branch.

cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn GuardIfElse() -> impl IntoView {
    let (name, _set_name) = signal(String::new());
    view! {
        <p>{move || if name.get().is_empty() { "\\u{2014}".to_string() } else { name.get() }}</p>
    }
}
```"""

GUARD_SHADOW = """Compiler-error guard: variable shadowing inside a closure (E0308/E0599 mismatched types).

Cause: a closure parameter shadows an outer variable of the same name (`set_nums.update(|v| v.push(v))` - here `v` inside is the &mut Vec, not the parsed i32), producing confusing type errors.
Fix: give closure parameters distinct names (`|ns| ns.push(v)`).

cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;

#[component]
pub fn GuardShadow() -> impl IntoView {
    let (nums, set_nums) = signal(vec![1i32]);
    let (text, _set_text) = signal(String::new());
    view! {
        <button on:click=move |_| {
            if let Ok(v) = text.get().trim().parse::<i32>() {
                set_nums.update(|ns| ns.push(v));
            }
        }>"Add"</button>
    }
}
```"""

GUARD_EXTERNAL_ASYNC = """Compiler-error guard (E0433/E0432): external crates `gloo`, `gloo_timers`, `wasm_bindgen` are NOT in the grading crate.

Observed in run-501: `use gloo::net::http::Request;`, `gloo_timers::future::TimeoutFuture` -> `cannot find module or crate gloo` (C069, C089).
Fix: async work uses leptos only - `AsyncDerived::new_unsync` (or `Resource`) + `spawn_local`; timers use `set_interval`/`set_timeout` from `leptos::prelude` with `on_cleanup(handle.clear())`.

cargo-check verified against leptos 0.9.0-rc2:

```rust
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn GuardAsync() -> impl IntoView {
    let (q, set_q) = signal("leptos".to_string());
    let res = AsyncDerived::new_unsync(move || {
        let qq = q.get();
        async move { vec![format!("{qq} docs")] }
    });
    let (secs, set_secs) = signal(0u32);
    Effect::new(move |_| {
        if let Ok(handle) = set_interval(move || set_secs.update(|s| *s += 1), Duration::from_secs(1)) {
            on_cleanup(move || handle.clear());
        }
    });
    view! {
        <div>
            <input prop:value=move || q.get() on:input=move |ev| set_q.set(event_target_value(&ev)) />
            <p>{move || res.get().map(|v| v.join(", ")).unwrap_or_default()}</p>
            <p>{secs}"s"</p>
        </div>
    }
}
```"""

ERROR_GUARDS = [
    {"kind": "guard", "guard_id": "err-e0525-fn-once", "tags": ["guard", "list-closures", "ownership", "event"],
     "fixes": "E0525", "text": GUARD_FN_ONCE},
    {"kind": "guard", "guard_id": "err-e0382-moved", "tags": ["guard", "ownership", "memo", "list-closures"],
     "fixes": "E0382", "text": GUARD_MOVED},
    {"kind": "guard", "guard_id": "err-e0308-if-else", "tags": ["guard", "conditional"],
     "fixes": "E0308", "text": GUARD_IF_ELSE},
    {"kind": "guard", "guard_id": "err-shadowing", "tags": ["guard", "ownership", "event", "input/form"],
     "fixes": "E0308/E0599", "text": GUARD_SHADOW},
    {"kind": "guard", "guard_id": "err-external-crate-async", "tags": ["guard", "async/resource", "timer"],
     "fixes": "E0433/E0432", "text": GUARD_EXTERNAL_ASYNC},
]


def feature_tags(text):
    return [name for name, rx in FEATURE_RULES if rx.search(text)]


def annotate_book_doc(doc):
    text = doc["text"]
    tags = feature_tags(text)
    if EXTERNAL_CRATE_RE.search(text):
        doc["text"] = EXTERNAL_CRATE_ANNOTATION + text
        tags = sorted(set(tags) | {"external-crate"})
    doc["tags"] = tags
    doc["source"] = "book"
    doc["kind"] = "book-chunk"
    return doc


def pair_docs_v1(pair_dir):
    meta = json.loads((pair_dir / "pair.json").read_text())
    if meta.get("split") != "train":
        return []
    pid = meta["id"]
    golden = (pair_dir / "lib.rs").read_text()
    react = (pair_dir / "App.tsx").read_text()
    tags = meta.get("tags", [])
    header = (f"pair {pid} ({meta.get('tier')}) {meta.get('title')} "
              f"tags: {', '.join(tags)}")
    docs = [
        {"source": "train-pair", "kind": "golden", "pair_id": pid,
         "title": meta.get("title"), "tier": meta.get("tier"),
         "tags": sorted(set(tags) | set(feature_tags(golden))),
         "text": f"{header}\nLeptos 0.9.0-rc2 golden (cargo-check verified):\n{golden}"},
        {"source": "train-pair", "kind": "react", "pair_id": pid,
         "title": meta.get("title"), "tier": meta.get("tier"),
         "tags": sorted(set(tags) | set(feature_tags(react))),
         "text": f"{header}\nReact source:\n{react}"},
        {"source": "train-pair", "kind": "meta", "pair_id": pid,
         "title": meta.get("title"), "tier": meta.get("tier"),
         "tags": sorted(set(tags) | set(feature_tags(meta.get("notes") or ""))),
         "text": (f"{header}\ntranslation notes: {meta.get('notes') or ''}")},
    ]
    return docs


def collect_docs():
    docs = []
    for g in guard_doc():
        g["tags"] = ["guard", "syntax"]
        docs.append(g)
    for g in ERROR_GUARDS:
        docs.append({"source": "error-guard", "kind": g["kind"], "pair_id": None,
                     "guard_id": g["guard_id"], "title": f"Fix for {g['fixes']}",
                     "tier": None, "tags": g["tags"], "fixes": g["fixes"], "text": g["text"]})
    for md in sorted(BOOK_DIR.glob("*.md")):
        for raw in chunk_book_markdown(md.read_text(), md.name):
            docs.append(annotate_book_doc(raw))
    heldout = set()
    n_pairs = 0
    for pd in sorted(p for p in PAIRS_DIR.iterdir() if p.is_dir()):
        meta = json.loads((pd / "pair.json").read_text())
        if meta.get("split") != "train":
            heldout.add(meta["id"])
        pd_docs = pair_docs_v1(pd)
        if pd_docs:
            n_pairs += 1
        docs.extend(pd_docs)
    return docs, heldout, n_pairs


def write_index(docs, version, out, heldout, n_pairs, manifest_extra=None):
    leaked = sorted({d["pair_id"] for d in docs if d.get("pair_id") and d["pair_id"] in heldout})
    if leaked:
        raise SystemExit(f"HELD-OUT LEAKAGE in index: {leaked}")
    vectors = build_vectors(docs)
    golden_version = (DATA / "golden_version.txt").read_text().strip()
    index = {
        "index_version": version,
        "embedder": "hashed-tfidf-unigram",
        "dim": 1 << 16,
        "golden_set_version": golden_version,
        "leptos_target": "0.9.0-rc2",
        "doc_count": len(docs),
        "pair_count": n_pairs,
        "docs": [],
    }
    for d, v in zip(docs, vectors):
        index["docs"].append({
            "id": f"{d['source']}:{d.get('pair_id') or d.get('guard_id') or d.get('source_file') or d.get('heading', '')}:{d.get('kind', '')}:{len(index['docs'])}",
            "source": d["source"],
            "kind": d.get("kind", "book-chunk"),
            "pair_id": d.get("pair_id"),
            "guard_id": d.get("guard_id"),
            "fixes": d.get("fixes"),
            "title": d.get("title") or d.get("heading"),
            "tier": d.get("tier"),
            "tags": d.get("tags", []),
            "source_file": d.get("source_file"),
            "text": d["text"],
            "vector": v,
        })
    out = Path(out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(index))
    manifest = {
        "index": out.name,
        "index_version": version,
        "leptos_target": "0.9.0-rc2",
        "golden_set_version": golden_version,
        "doc_count": len(docs),
        "book_chunks": sum(1 for d in docs if d["source"] == "book"),
        "external_crate_chunks": sum(1 for d in docs if "external-crate" in d.get("tags", [])),
        "guard_chunks": sum(1 for d in docs if d.get("kind") == "guard"),
        "error_guard_chunks": sum(1 for d in docs if d["source"] == "error-guard"),
        "exemplar_chunks": sum(1 for d in docs if d["source"] == "exemplar"),
        "train_pairs": n_pairs,
        "pair_chunks": sum(1 for d in docs if d["source"] == "train-pair"),
        "heldout_pairs_indexed": 0,
        "book_files": sorted(p.name for p in BOOK_DIR.glob("*.md")),
    }
    if manifest_extra:
        manifest.update(manifest_extra)
    (out.parent / f"manifest-{version}.json").write_text(json.dumps(manifest, indent=2))
    print(f"wrote {out} ({out.stat().st_size} bytes)")
    print(json.dumps(manifest, indent=2))
    return index


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(OUT))
    args = ap.parse_args()
    docs, heldout, n_pairs = collect_docs()
    write_index(docs, "v1", args.out, heldout, n_pairs)


if __name__ == "__main__":
    main()
