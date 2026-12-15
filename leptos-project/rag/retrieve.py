#!/usr/bin/env python3
"""Retrieve RAG v0 chunks for a React component.

Kept separate from run_ollama_baseline.py so retrieval can later swap
TF-IDF/JSON for embeddings/vector DB without bloating the runner.
"""
import hashlib
import json
from pathlib import Path

from build_rag_index import ROOT, tokenize, hash_token

DEFAULT_INDEX = ROOT / "leptos-data" / "rag" / "index-v0.json"


def load_index(path=DEFAULT_INDEX):
    path = Path(path)
    raw = path.read_bytes()
    index = json.loads(raw)
    index["_path"] = str(path)
    index["_sha256"] = hashlib.sha256(raw).hexdigest()
    return index


def _embed_query(text):
    vec = {}
    for token in tokenize(text):
        idx, sign = hash_token(token)
        vec[idx] = vec.get(idx, 0.0) + sign
    norm = sum(w * w for w in vec.values()) ** 0.5 or 1.0
    return {i: w / norm for i, w in vec.items()}


def _cosine(qv, dv):
    if len(qv) > len(dv):
        qv, dv = dv, qv
    return sum(w * dv.get(i, 0.0) for i, w in qv.items())


def retrieve(index, query_text, k=3, exclude_pair_id=None):
    """Return top-k non-guard chunks. Guard is added once by format_context."""
    qv = _embed_query(query_text)
    scored = []
    for doc in index["docs"]:
        if doc.get("kind") == "guard":
            continue
        if exclude_pair_id and doc.get("pair_id") == exclude_pair_id:
            continue
        vector = {int(i): w for i, w in doc["vector"].items()}
        scored.append((_cosine(qv, vector), doc))
    scored.sort(key=lambda item: item[0], reverse=True)
    golden_by_pair = {
        d["pair_id"]: d for d in index["docs"]
        if d.get("source") == "train-pair" and d.get("kind") == "golden"
    }
    results = []
    seen_pairs = set()
    for score, doc in scored:
        pair_id = doc.get("pair_id")
        if pair_id:
            if pair_id in seen_pairs:
                continue
            seen_pairs.add(pair_id)
            # React/meta chunks are good for matching; golden is useful context.
            doc = golden_by_pair.get(pair_id, doc)
        results.append({"score": round(score, 4), **doc})
        if len(results) >= k:
            break
    return results


def format_context(index, chunks):
    parts = []
    for doc in index["docs"]:
        if doc.get("kind") == "guard":
            parts.append(f"## Syntax guard (always applies)\n\n{doc['text']}")
            break
    parts.append("\n## Retrieved examples (Leptos 0.9.0-rc2)")
    for chunk in chunks:
        label = chunk.get("pair_id") or chunk.get("source_file") or ""
        parts.append(
            f"\n### [{chunk['source']}/{chunk.get('kind')}] {label} "
            f"{chunk.get('title') or ''} (score {chunk['score']:.3f})\n{chunk['text']}"
        )
    return "\n".join(parts)


def retrieve_context(index, query_text, k=3, exclude_pair_id=None):
    if index.get("index_version") in ("v1", "v2", "v3"):
        from retrieve_v1 import retrieve_context_v1
        return retrieve_context_v1(index, query_text, k=k, exclude_pair_id=exclude_pair_id)
    chunks = retrieve(index, query_text, k=k, exclude_pair_id=exclude_pair_id)
    return format_context(index, chunks), chunks
