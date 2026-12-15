# Gradio prompt lab (local UI)

`leptos-project/gradio_app.py` is a local UI for fast prompt/RAG iteration: paste a
React TSX component, pick a prompt version and RAG index, generate Leptos with the
local Ollama model, and grade the output inline with the same `cargo check` gate as
the graded runs. It is the local precursor to the Modal demo (epic #28).

## Setup

```bash
git checkout vibe/gradio-prompt-lab-e237a8   # or main once PR #49 merges
pip install gradio requests
ollama serve                                  # model must be pulled, e.g. ollama pull gpt-oss:20b
python3 leptos-project/gradio_app.py          # opens http://127.0.0.1:7860
```

## UI controls

| Control | Meaning |
| --- | --- |
| Held-out pair | Prefills the TSX box from `leptos-data/pairs/<ID>/App.tsx` (the 20 held-out; `(adhoc)` = paste your own) |
| Prompt version | Auto-listed from `leptos-data/prompts/*.txt` (v1...v6 once those PRs land); default = newest |
| RAG index | `none (rag-k 0)`, `index-v0.json`, `index-v1.json`, `index-v2.json` |
| rag-k | Retrieved chunks per generation (0 = off) |
| Model / think / num-ctx | Ollama model, reasoning level, context window (match graded runs: gpt-oss:20b, low, 8192) |

## Buttons

- **Generate** — sends system = prompt (+ RAG context if enabled), user = TSX + the
  hard-rules reminder, exactly like `run_ollama_baseline.py`. Output is raw Rust.
- **Grade** — writes the output to `leptos-grade/src/graded.rs`, runs
  `cargo check` against leptos 0.9.0-rc2, shows PASS/FAIL + first `error[...]` line,
  then restores `graded.rs` to the C001 golden.

## Logging semantics (important)

Every graded attempt appends a row to `leptos-data/results/ui_attempts.csv`
(`ts, pair_id, prompt, prompt_sha256, rag, model, pass`). This file is **not**
`scoreboard.csv`: UI iterations are debug evidence, never eval scores. Use
`run-debug-*` naming in your head for these; formal experiments stay in the
8xx/9xx blocks (see [RUN_MATRIX.md](RUN_MATRIX.md)).

## Relation to the pipeline

Same pieces as a graded run — prompt file, RAG index + `retrieve.py`, Ollama
endpoint, `leptos-grade` gate — so what you validate in the UI transfers directly
to `run_ollama_baseline.py`. When a prompt version wins in the UI, promote it to a
formal run (e.g. run-702/703/803/804) and let `grade_run.py` + `audit_rag.py` score
it on all 20 held-out pairs.
