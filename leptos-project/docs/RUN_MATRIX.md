# React → Leptos run matrix

Clean restart plan, 11 Dec 2026.

## Rules

- Same frozen held-out 20 for every full run.
- Same grader: `cargo check` against Leptos 0.9.0-rc2.
- Temperature 0, seed 42, context 4096, max 1024 output tokens for Ollama runs.
- Smoke C001 first for each new model/prompt pair.
- Raw output compile@1 is the primary score.
- Extracted-fence diagnostic only if raw outputs contain fences.
- Old runs stay as legacy evidence; do not delete them.

## Legacy mapping

| Legacy run | Clean label | Result |
| --- | --- | ---: |
| `run-002b-baseline-qwen7b-ollama-q4km` | Qwen2.5-Coder-7B + prompt v1 | 0/20 |
| `run-002b-baseline-qwen7b-ollama-q4km-extracted-diagnostic` | Qwen2.5 v1 fence-extracted diagnostic | 0/20 |
| `run-105-qwen25-prompt-v2-no-fence` | Qwen2.5-Coder-7B + prompt v2 | 3/20 |

## Clean run order

| Order | Run ID | Model | Prompt | Purpose | Status |
| ---: | --- | --- | --- | --- | --- |
| 1 | `run-201-qwen25-coder7b-prompt-v1` | `qwen2.5-coder:7b` | `translate-v1.txt` | Raw baseline | Legacy result exists: 0/20 |
| 2 | `run-202-qwen25-coder7b-prompt-v2` | `qwen2.5-coder:7b` | `translate-v2-no-fence.txt` | Prompt effect | Legacy result exists: 3/20 |
| 3 | `run-203-qwen35-9b-prompt-v1` | `qwen3.5:9b-q4_K_M` | `translate-v1.txt` | Newer model, raw prompt | Not run |
| 4 | `run-204-qwen35-9b-prompt-v2` | `qwen3.5:9b-q4_K_M` | `translate-v2-no-fence.txt` | Newer model + prompt | Not run |
| 5 | `run-205-gptoss20b-prompt-v1` | `gpt-oss:20b` | `translate-v1.txt` | Open reference, raw prompt | Not run |
| 6 | `run-206-gptoss20b-prompt-v2` | `gpt-oss:20b` | `translate-v2-no-fence.txt` | Open reference + prompt | Not run |
| 7 | `run-301-frontier-openai-prompt-v1` | TBD exact model | `translate-v1.txt` | Frontier raw reference | Not run |
| 8 | `run-302-frontier-openai-prompt-v2` | TBD exact model | `translate-v2-no-fence.txt` | Frontier + prompt | Not run |
| 9 | `run-303-frontier-anthropic-prompt-v1` | TBD exact model | `translate-v1.txt` | Frontier raw reference | Not run |
| 10 | `run-304-frontier-anthropic-prompt-v2` | TBD exact model | `translate-v2-no-fence.txt` | Frontier + prompt | Not run |
| 11 | `run-305-frontier-google-prompt-v1` | TBD exact model | `translate-v1.txt` | Frontier raw reference | Not run |
| 12 | `run-306-frontier-google-prompt-v2` | TBD exact model | `translate-v2-no-fence.txt` | Frontier + prompt | Not run |
| 13 | `run-401-qwen25-tuned-r16-e3-prompt-v1` | Tuned Qwen2.5 adapter | `translate-v1.txt` | Fine-tuning effect vs run-201 | Not run |
| 14 | `run-402-qwen25-tuned-r16-e3-prompt-v2` | Tuned Qwen2.5 adapter | `translate-v2-no-fence.txt` | Fine-tuning + prompt vs run-202 | Not run |

## Commands: Qwen3.5 next

```bash
ollama pull qwen3.5:9b-q4_K_M

# Smoke v1
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v1.txt \
  --run-id run-203-qwen35-9b-prompt-v1 \
  --smoke
cat leptos-project/leptos-data/results/run-203-qwen35-9b-prompt-v1-smoke-c001/C001.rs

# Full v1
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v1.txt \
  --run-id run-203-qwen35-9b-prompt-v1
python3 leptos-project/grade_run.py run-203-qwen35-9b-prompt-v1
python3 leptos-project/report_run.py run-203-qwen35-9b-prompt-v1
cat leptos-project/leptos-data/results/run-203-qwen35-9b-prompt-v1/component_report.md

# Smoke v2
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v2-no-fence.txt \
  --run-id run-204-qwen35-9b-prompt-v2 \
  --smoke
cat leptos-project/leptos-data/results/run-204-qwen35-9b-prompt-v2-smoke-c001/C001.rs

# Full v2
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v2-no-fence.txt \
  --run-id run-204-qwen35-9b-prompt-v2
python3 leptos-project/grade_run.py run-204-qwen35-9b-prompt-v2
python3 leptos-project/report_run.py run-204-qwen35-9b-prompt-v2
cat leptos-project/leptos-data/results/run-204-qwen35-9b-prompt-v2/component_report.md
```

## Optional clean reruns of Qwen2.5

Only rerun if we want clean folders under the new IDs. Results should be near-identical because temperature is 0 and seed is fixed, but Ollama/runtime nondeterminism can still change outputs.

```bash
python3 leptos-project/run_ollama_baseline.py --model qwen2.5-coder:7b --prompt translate-v1.txt --run-id run-201-qwen25-coder7b-prompt-v1
python3 leptos-project/grade_run.py run-201-qwen25-coder7b-prompt-v1
python3 leptos-project/report_run.py run-201-qwen25-coder7b-prompt-v1

python3 leptos-project/run_ollama_baseline.py --model qwen2.5-coder:7b --prompt translate-v2-no-fence.txt --run-id run-202-qwen25-coder7b-prompt-v2
python3 leptos-project/grade_run.py run-202-qwen25-coder7b-prompt-v2
python3 leptos-project/report_run.py run-202-qwen25-coder7b-prompt-v2
```
