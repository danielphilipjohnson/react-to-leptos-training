#!/usr/bin/env python3
"""Query RAG index v0. Retrieve top-k chunks for a text query or a pair's App.tsx.

Examples:
  python3 rag/rag_query.py "controlled text input prop:value event_target_value"
  python3 rag/rag_query.py --pair C081 --k 5 --source train-pair
  python3 rag/rag_query.py --pair C081 --augment > context.txt
"""
import argparse
import json
from pathlib import Path

from build_rag_index import DIM, ROOT, tokenize, hash_token

DEFAULT_INDEX = ROOT / "leptos-data" / "rag" / "index-v0.json"


def embed_query(text, idf=None):
    toks = tokenize(text)
    vec = {}
    for t in toks:
        idx, sign = hash_token(t)
        vec[idx] = vec.get(idx, 0.0) + sign
    norm = sum(w * w for w in vec.values()) ** 0.5 or 1.0
    return {i: w / norm for i, w in vec.items()}


def cosine(qv, dv):
    if len(qv) > len(dv):
        qv, dv = dv, qv
    return sum(w * dv.get(i, 0.0) for i, w in qv.items())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("query", nargs="?", default=None)
    ap.add_argument("--pair", help="use leptos-data/pairs/<ID>/App.tsx as the query")
    ap.add_argument("--k", type=int, default=5)
    ap.add_argument("--source", choices=["book", "train-pair"], default=None)
    ap.add_argument("--kind", default=None, help="filter pair chunks: golden|react|meta")
    ap.add_argument("--index", default=str(DEFAULT_INDEX))
    ap.add_argument("--augment", action="store_true",
                    help="print retrieved chunks as a prompt-ready context block")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    if args.pair:
        query_text = (ROOT / "leptos-data" / "pairs" / args.pair / "App.tsx").read_text()
    elif args.query:
        query_text = args.query
    else:
        ap.error("provide a query string or --pair ID")

    index = json.loads(Path(args.index).read_text())
    qv = embed_query(query_text)
    scored = []
    for d in index["docs"]:
        if args.source and d["source"] != args.source:
            continue
        if args.kind and d.get("kind") != args.kind:
            continue
        scored.append((cosine(qv, {int(k): v for k, v in d["vector"].items()}), d))
    scored.sort(key=lambda x: x[0], reverse=True)
    top = scored[: args.k]

    if args.json:
        print(json.dumps([{"score": round(s, 4), "id": d["id"], "source": d["source"],
                           "kind": d.get("kind"), "pair_id": d.get("pair_id"),
                           "title": d.get("title"),
                           "text": d["text"][:400]} for s, d in top], indent=2))
        return

    if args.augment:
        for d in index["docs"]:
            if d.get("kind") == "guard":
                print(f"## Syntax guard (always applies)\n\n{d['text']}")
        print("\n## Retrieved examples (Leptos 0.9.0-rc2, gate-verified goldens + book)")
        for s, d in top:
            label = d.get("pair_id") or d.get("source_file") or ""
            print(f"\n### [{d['source']}/{d.get('kind')}] {label} {d.get('title') or ''} (score {s:.3f})")
            print(d["text"])
        return

    for s, d in top:
        print(f"{s:.4f}  {d['id']}")
        print(f"      title: {d.get('title')}  tags: {','.join(d.get('tags') or [])}")
        preview = d["text"].replace("\n", " ")[:160]
        print(f"      {preview}...")


if __name__ == "__main__":
    main()
