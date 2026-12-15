# Local Ollama Runbook

Run any local Ollama model against the frozen held-out 20, grade with `cargo check`, and build the per-component report. This replaces the old Notion "Local Qwen Baseline — Step-by-Step" page.

## Prerequisites

```bash
ollama --version
cargo --version
python3 --version
ollama pull qwen2.5-coder:7b   # or your model
```

## Smoke test first (C001, a train example)

Never debug the pipeline on held-out components.

```bash
python3 leptos-project/run_ollama_baseline.py --model qwen2.5-coder:7b --prompt translate-v4-cheatsheet-fixed.txt --run-id run-XXX-model-prompt-v4 --smoke
python3 leptos-project/grade_run.py run-XXX-model-prompt-v4-smoke-c001
python3 leptos-project/report_run.py run-XXX-model-prompt-v4-smoke-c001
```

## Full held-out run

```bash
python3 leptos-project/run_ollama_baseline.py \
  --model qwen2.5-coder:7b \
  --prompt translate-v4-cheatsheet-fixed.txt \
  --run-id run-XXX-model-prompt-v4
python3 leptos-project/grade_run.py run-XXX-model-prompt-v4
python3 leptos-project/report_run.py run-XXX-model-prompt-v4
cat leptos-project/leptos-data/results/run-XXX-model-prompt-v4/component_report.md
```

Prompts live under `leptos-project/leptos-data/prompts/` — current: `translate-v4-cheatsheet-fixed.txt`, `translate-v5-hard-rules.txt`, `translate-v6-full.txt` (best; hard rules + examples). Pick with `--prompt <file>`.

Current best recipe (gpt-oss:20b, run-806 = 15/20): prompt v6-full + RAG v2 + the user reminder:

```bash
python3 leptos-project/run_ollama_baseline.py --model gpt-oss:20b \
  --run-id run-806-gptoss20b-prompt-v6full-rag-v2-think-low \
  --prompt translate-v6-full.txt --think-level low \
  --num-ctx 8192 --rag-k 4 --rag-index leptos-project/leptos-data/rag/index-v2.json \
  --user-reminder "Constraints: only \`use leptos::prelude::*;\` (+ \`std::time::Duration\` for timers). Clone any value used in more than one move closure. if/else branches must return the same type. Do not shadow outer variables. Output raw Rust only."
```

## RAG variant

Add `--rag-k 4 --rag-index leptos-project/leptos-data/rag/index-v2.json --num-ctx 8192 --num-predict 3000` (index-v0/v1/v2 under `leptos-data/rag/`; v2 has the ownership exemplars). Thinking models: label the track, e.g. `--think-level low` for gpt-oss, and put it in the run ID.

## Useful extras

- Single/few components (debug iteration): add `--only C035,C069` and use a `run-debug-*` id.
- Comparison report vs baselines: `python3 leptos-project/rag/audit_rag.py --run <run_id> --baselines run-806-...,run-805-...`.
- Behaviour check of a graded run: `python3 leptos-project/behaviour_harness.py <run_id>` (goldens sanity: `--goldens`).
- Compiler repair loop (9xx runs, labelled separately): `python3 leptos-project/repair_run.py <source_run> --run-id run-901-...-repair --prompt translate-v6-full.txt --rag-k 4 --rounds 3 --rag-index .../index-v2.json`, then `grade_run.py run-901-...`.
- Interactive prompt lab (Gradio): `python3 leptos-project/gradio_app.py` — see `docs/GRADIO_APP.md`.
- Run ID naming: see `docs/RUN_MATRIX.md` (8xx prompt-only, 9xx repair, never reuse).

## Rules

- Raw output is the primary score. Do not hand-edit generated `.rs` files before grading.
- Same frozen held-out 20, temperature 0, seed 42 for comparable runs.
- Change model, prompt, context, quantization or RAG: new run ID.
- Record compile@1 as count and percentage, passed/failed IDs, failure categories, and link the component report in the Notion hub scoreboard.
- Verify goldens any time: `python3 leptos-project/verify_goldens.py` (also runs in CI on every PR). CI: `.github/workflows/verify-goldens.yml`.
