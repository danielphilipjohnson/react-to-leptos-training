#!/usr/bin/env python3
"""Build RAG index v0 from Leptos book chunks + the 80 train pairs.

Pure-stdlib (no numpy/torch): hashed TF-IDF vectors, cosine similarity.
Index is written to leptos-data/rag/index-v0.json as a single self-contained file.
"""
import argparse
import hashlib
import json
import math
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "leptos-data"
BOOK_DIR = DATA / "rag" / "book"
PAIRS_DIR = DATA / "pairs"
OUT = DATA / "rag" / "index-v0.json"

DIM = 1 << 16
TOKEN_RE = re.compile(r"[A-Za-z_][A-Za-z0-9_']*|[0-9]+|\S")
HEADING_RE = re.compile(r"^(#{1,6})\s+", re.M)

BOOK_CHUNK_MAX = 1500
BOOK_CHUNK_OVERLAP = 200


def tokenize(text):
    return [t.lower() for t in TOKEN_RE.findall(text)]


def hash_token(token):
    h = int.from_bytes(hashlib.md5(token.encode()).digest()[:8], "little")
    return h % DIM, 1.0 if (h >> 63) & 1 else -1.0


def chunk_book_markdown(text, source_name):
    docs = []
    matches = list(HEADING_RE.finditer(text))
    starts = [(m.start(), m.group(0).strip("# ").strip()) for m in matches]
    if not starts:
        starts = [(0, source_name)]
    for i, (pos, heading) in enumerate(starts):
        end = starts[i + 1][0] if i + 1 < len(starts) else len(text)
        body = text[pos:end].strip()
        if not body:
            continue
        for piece in split_long(body, BOOK_CHUNK_MAX, BOOK_CHUNK_OVERLAP):
            docs.append({"source": "book", "source_file": source_name,
                         "heading": heading, "text": piece})
    return docs


def split_long(text, max_len, overlap):
    if len(text) <= max_len:
        return [text]
    pieces = []
    start = 0
    while start < len(text):
        end = min(start + max_len, len(text))
        if end < len(text):
            cut = text.rfind("\n\n", start + max_len // 2, end)
            if cut != -1:
                end = cut
        pieces.append(text[start:end].strip())
        if end >= len(text):
            break
        start = max(end - overlap, start + 1)
    return [p for p in pieces if p]


SYNTAX_GUARD_TEXT = """Leptos 0.9.0-rc2 syntax guard (CSR). Outputs using Leptos <= 0.7 APIs fail cargo check.

Banned (observed in run-201/run-203 outputs, 18-19 of 25 files) and their replacements:
- create_signal(v) -> let (s, set_s) = signal(v);  never create_signal::<T>
- RwSignal::new(v) / RwSignal(v) -> signal(v)
- create_memo(...) -> Memo::new(move |_| ...)
- create_effect(...) -> Effect::new(move |_| { ... })
- create_resource(...) -> Resource::new(...)
- Scope, cx, view! { cx, ... } -> view! { ... } with no scope argument; there is no cx in 0.9
- provide_context(cx, v) / use_context::<T>(cx) -> provide_context(v) / use_context::<T>()
- on:click=move |_, cx| ... -> on:click=move |_| ...
- ev.target.value / target_value / ev.value() -> event_target_value(&ev); checkbox -> event_target_checked(&ev)
- use_signal / readable_signal / Element -> never; use signal()/Memo/Effect from leptos::prelude::*

Always start with: use leptos::prelude::*;  #[component]  pub fn Name(...) -> impl IntoView."""


def guard_doc():
    return [{"source": "syntax-guard", "kind": "guard", "pair_id": None,
             "title": "Leptos 0.9.0-rc2 banned-API guard", "tier": None,
             "tags": ["guard", "syntax"], "text": SYNTAX_GUARD_TEXT}]


def pair_docs(pair_dir):
    meta = json.loads((pair_dir / "pair.json").read_text())
    if meta.get("split") != "train":
        return []
    pid = meta["id"]
    golden = (pair_dir / "lib.rs").read_text()
    react = (pair_dir / "App.tsx").read_text()
    header = (f"pair {pid} ({meta.get('tier')}) {meta.get('title')} "
              f"tags: {', '.join(meta.get('tags', []))}")
    docs = [
        {"source": "train-pair", "kind": "golden", "pair_id": pid,
         "title": meta.get("title"), "tier": meta.get("tier"),
         "tags": meta.get("tags", []),
         "text": f"{header}\nLeptos 0.9.0-rc2 golden (cargo-check verified):\n{golden}"},
        {"source": "train-pair", "kind": "react", "pair_id": pid,
         "title": meta.get("title"), "tier": meta.get("tier"),
         "tags": meta.get("tags", []),
         "text": f"{header}\nReact source:\n{react}"},
        {"source": "train-pair", "kind": "meta", "pair_id": pid,
         "title": meta.get("title"), "tier": meta.get("tier"),
         "tags": meta.get("tags", []),
         "text": (f"{header}\ntranslation notes: {meta.get('notes') or ''}")},
    ]
    return docs


def build_vectors(docs):
    tokens = [tokenize(d["text"]) for d in docs]
    df = {}
    for toks in tokens:
        for t in set(toks):
            df[t] = df.get(t, 0) + 1
    n = len(docs)
    idf = {t: math.log((n + 1) / (c + 1)) + 1.0 for t, c in df.items()}
    vectors = []
    for toks in tokens:
        tf = {}
        for t in toks:
            tf[t] = tf.get(t, 0) + 1
        vec = {}
        for t, c in tf.items():
            idx, sign = hash_token(t)
            vec[idx] = vec.get(idx, 0.0) + sign * (c / len(toks)) * idf[t]
        norm = math.sqrt(sum(w * w for w in vec.values())) or 1.0
        vectors.append({str(i): w / norm for i, w in vec.items()})
    return vectors


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(OUT))
    args = ap.parse_args()

    docs = []
    docs.extend(guard_doc())
    for md in sorted(BOOK_DIR.glob("*.md")):
        docs.extend(chunk_book_markdown(md.read_text(), md.name))
    pair_dirs = sorted(p for p in PAIRS_DIR.iterdir() if p.is_dir())
    n_pairs = 0
    for pd in pair_dirs:
        pd_docs = pair_docs(pd)
        if pd_docs:
            n_pairs += 1
        docs.extend(pd_docs)

    vectors = build_vectors(docs)
    golden_version = (DATA / "golden_version.txt").read_text().strip()
    index = {
        "index_version": "v0",
        "embedder": "hashed-tfidf-unigram",
        "dim": DIM,
        "golden_set_version": golden_version,
        "leptos_target": "0.9.0-rc2",
        "doc_count": len(docs),
        "pair_count": n_pairs,
        "docs": [],
    }
    for d, v in zip(docs, vectors):
        index["docs"].append({
            "id": f"{d['source']}:{d.get('pair_id') or d.get('source_file') or d.get('heading', '')}:{d.get('kind') or d.get('heading', '')}:{len(index['docs'])}", 
            "source": d["source"],
            "kind": d.get("kind", "book-chunk"),
            "pair_id": d.get("pair_id"),
            "title": d.get("title") or d.get("heading"),
            "tier": d.get("tier"),
            "tags": d.get("tags", []),
            "source_file": d.get("source_file"),
            "text": d["text"],
            "vector": v,
        })

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(index))
    manifest = {
        "index": out.name,
        "index_version": "v0",
        "leptos_target": "0.9.0-rc2",
        "golden_set_version": golden_version,
        "doc_count": len(docs),
        "book_chunks": sum(1 for d in docs if d["source"] == "book"),
        "guard_chunks": sum(1 for d in docs if d["source"] == "syntax-guard"),
        "train_pairs": n_pairs,
        "pair_chunks": sum(1 for d in docs if d["source"] == "train-pair"),
        "book_files": sorted(p.name for p in BOOK_DIR.glob("*.md")),
    }
    (out.parent / "manifest.json").write_text(json.dumps(manifest, indent=2))
    print(f"wrote {out} ({out.stat().st_size} bytes)")
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
