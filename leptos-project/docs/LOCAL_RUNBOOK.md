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

Prompts: `translate-v1.txt`, `translate-v2-no-fence.txt`, `translate-v3-cheatsheet.txt`, `translate-v4-cheatsheet-fixed.txt` under `leptos-project/leptos-data/prompts/`.

## RAG variant

Add `--rag-k 3 --num-ctx 8192 --num-predict 3000`. Thinking models: label the track, e.g. `--think-level low` for gpt-oss, and put it in the run ID.

## Rules

- Raw output is the primary score. Do not hand-edit generated `.rs` files before grading.
- Same frozen held-out 20, temperature 0, seed 42 for comparable runs.
- Change model, prompt, context, quantization or RAG: new run ID.
- Record compile@1 as count and percentage, passed/failed IDs, failure categories, and link the component report in the Notion hub scoreboard.
- Verify goldens any time: `python3 leptos-project/verify_goldens.py` (on the verify branch until merged).
