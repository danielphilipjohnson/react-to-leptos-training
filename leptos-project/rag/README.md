# RAG v0 — retrieval index over the Leptos book + 80 train pairs

V0 is deliberately dependency-free (pure stdlib Python): hashed TF-IDF
unigram vectors (2^16 dims, signed hashing) with cosine similarity, stored
as one self-contained JSON file. It exists to counter the dominant failure
mode in the runs so far: models emitting outdated Leptos syntax. Every
train-pair chunk in the index is a `cargo check`-verified 0.9.0-rc2 golden.

## Corpus

- `leptos-data/rag/book/*.md` — 13 chapters of the Leptos book
  (leptos-rs/book, main branch): view/components/iteration/forms/control
  flow/parent-child/children, reactivity (signals, effects, functions),
  resources. Chunked by markdown heading, max 1500 chars with 200-char
  overlap.
- `leptos-data/pairs/C*/` — the 80 train pairs only (held-out 20 are never
  indexed; verified: 0 held-out pairs in the index). Each pair contributes
  3 chunks: `golden` (lib.rs), `react` (App.tsx), `meta` (pair.json notes/tags).
- 1 `syntax-guard` chunk: banned Leptos <= 0.7 APIs observed in the run
  outputs (run-201: 34x `create_signal`, 19x `view! { cx`, 11x `Scope`) mapped
  to their 0.9.0-rc2 replacements. `--augment` always prepends it.

## Build

```bash
python3 leptos-project/rag/build_rag_index.py
# -> leptos-data/rag/index-v0.json + leptos-data/rag/manifest.json
```

## Query

```bash
# free-text query
python3 leptos-project/rag/rag_query.py "controlled input prop:value event_target_value" --k 5

# retrieve by a pair's React source (held-out pair as query is the eval path)
python3 leptos-project/rag/rag_query.py --pair C012 --k 4 --kind golden

# prompt-ready context block (prepend to translate-v4 prompt for a RAG run)
python3 leptos-project/rag/rag_query.py --pair C012 --k 3 --augment

# machine-readable
python3 leptos-project/rag/rag_query.py "For keyed list" --json
```

Filters: `--source book|train-pair`, `--kind golden|react|meta`.

## Suggested RAG run shape

`translate-v4-cheatsheet-fixed.txt` + `--augment` output (top-k train
goldens) + held-out `App.tsx`, same grader (cargo check vs 0.9.0-rc2),
temperature 0. New run IDs: `run-5xx-*-rag-v0`.

## Refreshing book chunks

`leptos-data/rag/book/` is vendored raw markdown from
`raw.githubusercontent.com/leptos-rs/book/main/src/` (see the fetch list in
`build_rag_index.py`'s sibling script history). Re-fetch, then rebuild the
index. Note the book tracks latest stable Leptos; the gate-verified goldens
are the authoritative 0.9.0-rc2 reference.
