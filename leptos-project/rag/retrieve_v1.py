#!/usr/bin/env python3
"""RAG v1 retrieval: feature-aware reranking over index-v1.json.

Differences from v0 (issue #21):
- Detects features in the React source (ownership/clone, list closures,
  async/resource, context, timer, input/form, conditional, memo, event,
  checkbox) and boosts docs whose tags overlap.
- Deprioritizes book chunks annotated `external-crate` (gloo, wasm_bindgen, ...).
- Always attaches the syntax guard plus the error-guard chunks whose tags
  match the detected features (FnOnce, moved value, if/else types,
  shadowing, external-crate async).

Same return shape as retrieve.py so run_ollama_baseline.py works unchanged
when pointed at index-v1.json.
"""
import re

from build_rag_index import hash_token, tokenize

FEATURE_PATTERNS = [
    ("ownership", re.compile(r"\.clone\(\)|\bmove\b|\.map\(|\.to_vec\(\)|spread|\.\.\.", re.I)),
    ("list-closures", re.compile(r"\.map\(|\.filter\(|\.sort\(|key=|For\b|keys?", re.I)),
    ("async/resource", re.compile(r"useEffect|async|await|fetch\(|axios|Promise", re.I)),
    ("context", re.compile(r"createContext|useContext|Provider", re.I)),
    ("timer", re.compile(r"setInterval|setTimeout|set_interval|set_timeout|Date\.now", re.I)),
    ("input/form", re.compile(r"<input|<textarea|<form|onChange|onInput|value=|placeholder", re.I)),
    ("conditional", re.compile(r"\?\s*[^:]|&&|\|\|", re.I)),
    ("memo", re.compile(r"useMemo|useCallback", re.I)),
    ("event", re.compile(r"onClick|onSubmit|onChange|onInput|on:click", re.I)),
    ("checkbox", re.compile(r"checkbox|checked=|onChange.*checked", re.I)),
]

FEATURE_BOOST = 0.15
DISCRIMINATIVE_BOOST = 0.30
DISCRIMINATIVE_FEATURES = {"async/resource", "context", "timer", "checkbox"}
EXEMPLAR_BOOST = 0.35
EXTERNAL_CRATE_PENALTY = 0.5


def detect_features(query_text):
    return {name for name, rx in FEATURE_PATTERNS if rx.search(query_text)}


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


def rerank(index, query_text, k=4, exclude_pair_id=None):
    """Return (chunks, features). Chunks are top-k after feature reranking;
    guard chunks are attached separately by format_context_v1."""
    features = detect_features(query_text)
    qv = _embed_query(query_text)
    scored = []
    for doc in index["docs"]:
        if doc.get("kind") == "guard":
            continue
        if exclude_pair_id and doc.get("pair_id") == exclude_pair_id:
            continue
        vector = {int(i): w for i, w in doc["vector"].items()}
        base = _cosine(qv, vector)
        matched = set(doc.get("tags") or []) & features
        score = base + sum(
            DISCRIMINATIVE_BOOST if f in DISCRIMINATIVE_FEATURES else FEATURE_BOOST
            for f in matched
        )
        if doc.get("source") == "exemplar" and matched:
            score += EXEMPLAR_BOOST
        if "external-crate" in (doc.get("tags") or []):
            score -= EXTERNAL_CRATE_PENALTY
        scored.append((score, base, doc))
    scored.sort(key=lambda item: item[0], reverse=True)
    golden_by_pair = {
        d["pair_id"]: d for d in index["docs"]
        if d.get("source") == "train-pair" and d.get("kind") == "golden"
    }
    results = []
    seen_pairs = set()
    for score, base, doc in scored:
        pair_id = doc.get("pair_id")
        if pair_id:
            if pair_id in seen_pairs:
                continue
            seen_pairs.add(pair_id)
            doc = golden_by_pair.get(pair_id, doc)
        results.append({"score": round(score, 4), "base_score": round(base, 4), **doc})
        if len(results) >= k:
            break
    return results, features


def select_guards(index, features):
    syntax, error_guards = [], []
    for doc in index["docs"]:
        if doc.get("kind") != "guard":
            continue
        tags = set(doc.get("tags") or [])
        if "syntax" in tags:
            syntax.append(doc)
        elif not features or (tags & features):
            error_guards.append(doc)
    return syntax + error_guards


def select_exemplars(index, features):
    out = []
    for doc in index["docs"]:
        if doc.get("source") != "exemplar":
            continue
        if not features or (set(doc.get("tags") or []) & features):
            out.append(doc)
    return out


def format_context_v1(index, chunks, features):
    parts = []
    for doc in select_guards(index, features):
        label = doc.get("guard_id") or "syntax-guard"
        parts.append(f"## Guard [{label}] (always applies)\n\n{doc['text']}")
    exemplars = select_exemplars(index, features)
    if exemplars:
        parts.append("\n## Verified exemplars (cargo-check passed vs leptos 0.9.0-rc2)")
        for doc in exemplars:
            parts.append(f"\n### [{doc.get('guard_id')}] {doc.get('title') or ''}\n{doc['text']}")
    parts.append("\n## Retrieved examples (Leptos 0.9.0-rc2, gate-verified goldens + book)")
    parts.append(f"\n(detected features: {', '.join(sorted(features)) or 'none'})")
    for chunk in chunks:
        label = chunk.get("pair_id") or chunk.get("source_file") or ""
        parts.append(
            f"\n### [{chunk['source']}/{chunk.get('kind')}] {label} "
            f"{chunk.get('title') or ''} (score {chunk['score']:.3f})\n{chunk['text']}"
        )
    return "\n".join(parts)


def retrieve_context_v1(index, query_text, k=4, exclude_pair_id=None):
    chunks, features = rerank(index, query_text, k=k, exclude_pair_id=exclude_pair_id)
    return format_context_v1(index, chunks, features), chunks
