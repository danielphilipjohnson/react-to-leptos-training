# React → Leptos run matrix

Clean model × prompt matrix, updated 11 Dec 2026.

## Rules

- Same frozen held-out 20 for every full run.
- Same grader: `cargo check` against Leptos 0.9.0-rc2.
- Temperature 0, seed 42, context 4096, max 1024 output tokens for Ollama runs.
- Thinking mode off by default (`think: false`) for comparability; thinking-on needs a separate run ID.
- Smoke C001 first for each new model/prompt pair.
- Raw output compile@1 is the primary score.
- Extracted-fence diagnostic only if raw outputs contain fences.
- Old runs stay as legacy evidence; do not delete them.
- Do not benchmark-collect forever: local references stop after Qwen3.8 unless one surprises us.

## Legacy mapping

| Legacy run | Clean label | Result |
| --- | --- | ---: |
| `run-002b-baseline-qwen7b-ollama-q4km` | Qwen2.5-Coder-7B + prompt v1 | 0/20 |
| `run-002b-baseline-qwen7b-ollama-q4km-extracted-diagnostic` | Qwen2.5 v1 fence-extracted diagnostic | 0/20 |
| `run-105-qwen25-prompt-v2-no-fence` | Qwen2.5-Coder-7B + prompt v2 | 3/20 |

## Local models available

Observed from Daniel's `ollama list` on 11 Dec 2026:

| Model | Size | Priority |
| --- | ---: | --- |
| `qwen3.5:9b-q4_K_M` | 6.6 GB | Must test |
| `qwen2.5-coder:7b` | 4.7 GB | Done |
| `gpt-oss:20b` | 13 GB | Must test |
| `glm-4.7-flash:latest` | 19 GB | Worth testing |
| `devstral-2:latest` | 74 GB | Worth testing, large/slow |
| `qwen3.8:27b` | 17 GB | Worth testing |
| `gemma4:12b` | 8.0 GB | Optional |
| `deepseek-v2:16b` | 8.9 GB | Optional |
| `mimo-v2.6:latest` | 6.6 GB | Optional |
| `mistral:latest` | 4.4 GB | Optional |
| `gpt-oss-20b-32k:latest` | 13 GB | Only if labelled separately from `gpt-oss:20b` |

## Clean run order

| Order | Run ID | Model | Prompt | Purpose | Status |
| ---: | --- | --- | --- | --- | --- |
| 1 | `run-201-qwen25-coder7b-prompt-v1` | `qwen2.5-coder:7b` | `translate-v1.txt` | Raw baseline | Done: 0/20 |
| 2 | `run-202-qwen25-coder7b-prompt-v2` | `qwen2.5-coder:7b` | `translate-v2-no-fence.txt` | Prompt effect | Done: 3/20 |
| 3 | `run-203-qwen35-9b-prompt-v1` | `qwen3.5:9b-q4_K_M` | `translate-v1.txt` | Newer model, raw prompt | Next |
| 4 | `run-204-qwen35-9b-prompt-v2` | `qwen3.5:9b-q4_K_M` | `translate-v2-no-fence.txt` | Newer model + prompt | Not run |
| 5 | `run-205-gptoss20b-prompt-v1` | `gpt-oss:20b` | `translate-v1.txt` | Open reference, raw prompt | Not run |
| 6 | `run-206-gptoss20b-prompt-v2` | `gpt-oss:20b` | `translate-v2-no-fence.txt` | Open reference + prompt | Not run |
| 7 | `run-207-glm47-flash-prompt-v1` | `glm-4.7-flash:latest` | `translate-v1.txt` | Strong local reference | Not run |
| 8 | `run-208-glm47-flash-prompt-v2` | `glm-4.7-flash:latest` | `translate-v2-no-fence.txt` | Strong local reference + prompt | Not run |
| 9 | `run-209-devstral2-prompt-v1` | `devstral-2:latest` | `translate-v1.txt` | Coding-specialist reference | Not run, large/slow |
| 10 | `run-210-devstral2-prompt-v2` | `devstral-2:latest` | `translate-v2-no-fence.txt` | Coding-specialist + prompt | Not run, large/slow |
| 11 | `run-211-qwen38-27b-prompt-v1` | `qwen3.8:27b` | `translate-v1.txt` | Larger newer Qwen | Not run |
| 12 | `run-212-qwen38-27b-prompt-v2` | `qwen3.8:27b` | `translate-v2-no-fence.txt` | Larger newer Qwen + prompt | Not run |
| 13 | `run-301-frontier-openai-prompt-v1` | TBD exact model | `translate-v1.txt` | Frontier raw reference | Not run |
| 14 | `run-302-frontier-openai-prompt-v2` | TBD exact model | `translate-v2-no-fence.txt` | Frontier + prompt | Not run |
| 15 | `run-303-frontier-anthropic-prompt-v1` | TBD exact model | `translate-v1.txt` | Frontier raw reference | Not run |
| 16 | `run-304-frontier-anthropic-prompt-v2` | TBD exact model | `translate-v2-no-fence.txt` | Frontier + prompt | Not run |
| 17 | `run-305-frontier-google-prompt-v1` | TBD exact model | `translate-v1.txt` | Frontier raw reference | Not run |
| 18 | `run-306-frontier-google-prompt-v2` | TBD exact model | `translate-v2-no-fence.txt` | Frontier + prompt | Not run |
| 19 | `run-401-qwen25-tuned-r16-e3-prompt-v1` | Tuned Qwen2.5 adapter | `translate-v1.txt` | Fine-tuning effect vs run-201 | Not run |
| 20 | `run-402-qwen25-tuned-r16-e3-prompt-v2` | Tuned Qwen2.5 adapter | `translate-v2-no-fence.txt` | Fine-tuning + prompt vs run-202 | Not run |

## Optional local runs

Only if a model above surprises us or we need another family comparison:

| Run ID | Model | Prompt |
| --- | --- | --- |
| `run-213-gemma4-12b-prompt-v1` | `gemma4:12b` | `translate-v1.txt` |
| `run-214-gemma4-12b-prompt-v2` | `gemma4:12b` | `translate-v2-no-fence.txt` |
| `run-215-deepseek-v2-16b-prompt-v1` | `deepseek-v2:16b` | `translate-v1.txt` |
| `run-216-deepseek-v2-16b-prompt-v2` | `deepseek-v2:16b` | `translate-v2-no-fence.txt` |
| `run-217-mimo-v26-prompt-v1` | `mimo-v2.6:latest` | `translate-v1.txt` |
| `run-218-mimo-v26-prompt-v2` | `mimo-v2.6:latest` | `translate-v2-no-fence.txt` |
| `run-219-mistral-prompt-v1` | `mistral:latest` | `translate-v1.txt` |
| `run-220-mistral-prompt-v2` | `mistral:latest` | `translate-v2-no-fence.txt` |

## Command template

Replace `MODEL`, `PROMPT`, and `RUN_ID` from the table.

```bash
# Smoke C001 first
python3 leptos-project/run_ollama_baseline.py \
  --model MODEL \
  --prompt PROMPT \
  --run-id RUN_ID \
  --smoke
cat leptos-project/leptos-data/results/RUN_ID-smoke-c001/C001.rs

# Full held-out 20
python3 leptos-project/run_ollama_baseline.py \
  --model MODEL \
  --prompt PROMPT \
  --run-id RUN_ID
python3 leptos-project/grade_run.py RUN_ID
python3 leptos-project/report_run.py RUN_ID
cat leptos-project/leptos-data/results/RUN_ID/component_report.md
```

## Next commands: Qwen3.5

```bash
cd ~/Documents/LLM-engineering/react-to-leptos-training

# run-203 smoke, prompt v1
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v1.txt \
  --run-id run-203-qwen35-9b-prompt-v1 \
  --smoke
cat leptos-project/leptos-data/results/run-203-qwen35-9b-prompt-v1-smoke-c001/C001.rs

# run-203 full, prompt v1
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v1.txt \
  --run-id run-203-qwen35-9b-prompt-v1
python3 leptos-project/grade_run.py run-203-qwen35-9b-prompt-v1
python3 leptos-project/report_run.py run-203-qwen35-9b-prompt-v1
cat leptos-project/leptos-data/results/run-203-qwen35-9b-prompt-v1/component_report.md

# run-204 smoke, prompt v2
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v2-no-fence.txt \
  --run-id run-204-qwen35-9b-prompt-v2 \
  --smoke
cat leptos-project/leptos-data/results/run-204-qwen35-9b-prompt-v2-smoke-c001/C001.rs

# run-204 full, prompt v2
python3 leptos-project/run_ollama_baseline.py \
  --model qwen3.5:9b-q4_K_M \
  --prompt translate-v2-no-fence.txt \
  --run-id run-204-qwen35-9b-prompt-v2
python3 leptos-project/grade_run.py run-204-qwen35-9b-prompt-v2
python3 leptos-project/report_run.py run-204-qwen35-9b-prompt-v2
cat leptos-project/leptos-data/results/run-204-qwen35-9b-prompt-v2/component_report.md
```
