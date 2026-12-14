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

## RAG v1 — feature-aware retrieval (issue #21)

v1 (`index-v1.json`, built by `build_rag_index_v1.py`) improves on v0 after
run-501 (9/20, same as prompt-only run-225, gained C040/C078, lost C016/C059;
retrieval was dominated by C064/C100 — see
`leptos-data/results/run-501-*/rag_audit.md`):

- **External-crate chunks annotated**: book chunks teaching `gloo`,
  `wasm_bindgen`, `reqwest`, ... carry an `[EXTERNAL CRATE EXAMPLE]` warning,
  are tagged `external-crate`, and retrieval applies a penalty so they leave
  the top-k (the grading crate has no such crates; run-501's C069/C089 failed
  with `cannot find module or crate gloo`).
- **Error-guard chunks**: five new `error-guard` chunks, one per observed
  compiler failure — E0525 FnOnce, E0382 moved value, E0308 if/else types,
  variable shadowing, external-crate async. Every embedded example is
  cargo-check verified against leptos 0.9.0-rc2. Guards matching the detected
  features are always attached to the context.
- **Feature-aware reranking** (`retrieve_v1.py`): detects features in the
  React source (ownership, list-closures, async/resource, context, timer,
  input/form, conditional, memo, event, checkbox) and boosts docs with
  overlapping tags; discriminative features (async/resource, context, timer,
  checkbox) get a larger boost. `retrieve.py` dispatches on the index's
  `index_version`, so the runner needs no changes.

Build / query / audit:

```bash
python3 leptos-project/rag/build_rag_index_v1.py        # -> index-v1.json + manifest-v1.json
python3 leptos-project/rag/audit_rag.py --run run-501-gptoss20b-prompt-v4-rag-v0-think-low \
    --baselines run-225-gptoss20b-prompt-v4-think-low       # -> results/<run>/rag_audit.md
```

Rerun on the frozen held-out 20 as a new labelled RAG version (run-502):

```bash
python3 leptos-project/run_ollama_baseline.py --model gpt-oss:20b \
  --run-id run-502-gptoss20b-prompt-v4-rag-v1-think-low \
  --prompt translate-v4-cheatsheet-fixed.txt --think-level low \
  --num-ctx 8192 --rag-k 4 \
  --rag-index leptos-project/leptos-data/rag/index-v1.json
python3 leptos-project/grade_run.py run-502-gptoss20b-prompt-v4-rag-v1-think-low
python3 leptos-project/report_run.py run-502-gptoss20b-prompt-v4-rag-v1-think-low
python3 leptos-project/rag/audit_rag.py --run run-502-gptoss20b-prompt-v4-rag-v1-think-low \
  --baselines run-225-gptoss20b-prompt-v4-think-low,run-501-gptoss20b-prompt-v4-rag-v0-think-low
```

Held-out pairs are never indexed (asserted at build time; verified 0/20 in
`index-v1.json`).

## run-503: prompt v5 hard rules + user-message reminder

run-502 (v1) scored 9/20 - level with run-225/run-501 - and the same failure
families (E0382, E0308, FnOnce, gloo) appear in prompt-only run-225, so the
prompt is the binding constraint. v5 (`translate-v5-hard-rules.txt`) prepends a
5-line HARD RULES block (no external imports, clone multi-use captures, same-type
if/else branches, no shadowing, Fn-safe handlers), and the runner appends a
reminder to the user message:

```bash
python3 leptos-project/run_ollama_baseline.py --model gpt-oss:20b \
  --run-id run-503-gptoss20b-prompt-v5-rag-v1-think-low \
  --prompt translate-v5-hard-rules.txt --think-level low \
  --num-ctx 8192 --rag-k 4 --rag-index leptos-project/leptos-data/rag/index-v1.json \
  --user-reminder "Constraints: only \`use leptos::prelude::*;\` (+ \`std::time::Duration\` for timers). Clone any value used in more than one move closure. if/else branches must return the same type. Do not shadow outer variables. Output raw Rust only."
python3 leptos-project/grade_run.py run-503-gptoss20b-prompt-v5-rag-v1-think-low
python3 leptos-project/rag/audit_rag.py --run run-503-gptoss20b-prompt-v5-rag-v1-think-low \
  --baselines run-225-gptoss20b-prompt-v4-think-low,run-501-gptoss20b-prompt-v4-rag-v0-think-low,run-502-gptoss20b-prompt-v4-rag-v1-think-low
```

## RAG v2 — ownership exemplars (issue #34)

`build_rag_index_v2.py` = v1 + 3 `exemplar` docs, each cargo-check verified
against leptos 0.9.0-rc2, targeting run-503's E0382/E0525 failures:
`ex-for-row-multi-closure` (For row value in class + on:click + label),
`ex-memo-vec-len` (Vec moved into Memo, len hoisted), `ex-update-no-shadow`
(update() param must not shadow). `retrieve_v1.py` attaches feature-matching
exemplars alongside the guards and boosts them in reranking. Rerun:

```bash
python3 leptos-project/run_ollama_baseline.py --model gpt-oss:20b \
  --run-id run-701-gptoss20b-prompt-v5-rag-v2-think-low \
  --prompt translate-v5-hard-rules.txt --think-level low \
  --num-ctx 8192 --rag-k 4 --rag-index leptos-project/leptos-data/rag/index-v2.json \
  --user-reminder "Constraints: only \`use leptos::prelude::*;\` (+ \`std::time::Duration\` for timers). Clone any value used in more than one move closure. if/else branches must return the same type. Do not shadow outer variables. Output raw Rust only."
python3 leptos-project/grade_run.py run-701-gptoss20b-prompt-v5-rag-v2-think-low
python3 leptos-project/rag/audit_rag.py --run run-701-gptoss20b-prompt-v5-rag-v2-think-low \
  --baselines run-503-gptoss20b-prompt-v5-rag-v1-think-low,run-504-gptoss20b-prompt-v5-think-low
```

## Ablations (issue #35)

run-503 changed two variables at once (prompt v5 + RAG v1). To attribute the
11/20, run prompt v5 with RAG off (rag-k 0), same reminder as run-503:

```bash
python3 leptos-project/run_ollama_baseline.py --model gpt-oss:20b \
  --run-id run-504-gptoss20b-prompt-v5-think-low \
  --prompt translate-v5-hard-rules.txt --think-level low \
  --num-ctx 8192 --rag-k 0 \
  --user-reminder "Constraints: only \`use leptos::prelude::*;\` (+ \`std::time::Duration\` for timers). Clone any value used in more than one move closure. if/else branches must return the same type. Do not shadow outer variables. Output raw Rust only."
python3 leptos-project/grade_run.py run-504-gptoss20b-prompt-v5-think-low
python3 leptos-project/rag/audit_rag.py --run run-504-gptoss20b-prompt-v5-think-low \
  --baselines run-225-gptoss20b-prompt-v4-think-low,run-503-gptoss20b-prompt-v5-rag-v1-think-low
```

Read: v5-noRAG vs run-503 (11/20) isolates RAG; v5-noRAG vs run-225 (v4, 9/20)
isolates the prompt. Also grep the run-504 outputs for gloo/wasm_bindgen/reqwest.

## Repair pass: compiler-error-to-fix as a generation step

`repair_run.py` re-prompts the model for each pair that failed `cargo check`,
feeding it the App.tsx, the previous output, and the full cargo error:

```bash
python3 leptos-project/repair_run.py run-502-gptoss20b-prompt-v4-rag-v1-think-low \
  --run-id run-602-gptoss20b-prompt-v5-rag-v1-repair --prompt translate-v5-hard-rules.txt \
  --model gpt-oss:20b --think-level low --rag-k 4 \
  --rag-index leptos-project/leptos-data/rag/index-v1.json
python3 leptos-project/grade_run.py run-602-gptoss20b-prompt-v5-rag-v1-repair
```

## Refreshing book chunks

`leptos-data/rag/book/` is vendored raw markdown from
`raw.githubusercontent.com/leptos-rs/book/main/src/` (see the fetch list in
`build_rag_index.py`'s sibling script history). Re-fetch, then rebuild the
index. Note the book tracks latest stable Leptos; the gate-verified goldens
are the authoritative 0.9.0-rc2 reference.
