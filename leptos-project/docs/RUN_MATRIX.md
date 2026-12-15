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

## Run ID naming convention

`run-<block><seq>-<model>-<prompt>-<rag>-<extra>`, blocks reserved:

| Block | Meaning | Examples |
| --- | --- | --- |
| 2xx | early prompt versions | run-225-gptoss20b-prompt-v4-think-low |
| 5xx | RAG versions (prompt+RAG runs) | run-503-gptoss20b-prompt-v5-rag-v1-think-low, run-504-...-prompt-v5-think-low (ablation, rag-k 0) |
| 6xx | gemma4 matrix (legacy; do not reuse — 602 is taken twice) | run-605-gemma4-12b-prompt-v4-rag-v0 |
| 7xx | RAG + prompt combos (index versions) | run-701-gptoss20b-prompt-v5-rag-v2-think-low |
| 8xx | prompt-only ablations (rag-k 0) | run-801-gptoss20b-prompt-v6a-think-low |
| 9xx | compiler repair loops | run-901-gptoss20b-prompt-v6-repair |
| 4xx | fine-tuned (QLoRA) adapter runs | run-410-qwen7b-qlora-r16-e3 |

Rules: one variable per run vs a named baseline; repair-loop runs carry `-repair` and are labelled separately from raw one-shot; never reuse a block/ID.

## Legacy mapping

| Legacy run | Clean label | Result |
| --- | --- | --- |
| `run-002b-baseline-qwen7b-ollama-q4km` | Qwen2.5-Coder-7B + prompt v1 | 0/20 |
| `run-002b-baseline-qwen7b-ollama-q4km-extracted-diagnostic` | Qwen2.5 v1 fence-extracted diagnostic | 0/20 |
| `run-105-qwen25-prompt-v2-no-fence` | Qwen2.5-Coder-7B + prompt v2 | 3/20 |

## Local models available

Observed from Daniel's `ollama list` on 11 Dec 2026:

| Model | Size | Priority |
| --- | --- | --- |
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
| --- | --- | --- | --- | --- | --- |
| 1 | `run-201-qwen25-coder7b-prompt-v1` | `qwen2.5-coder:7b` | `translate-v1.txt` | Raw baseline | Done: 0/20 |
| 2 | `run-202-qwen25-coder7b-prompt-v2` | `qwen2.5-coder:7b` | `translate-v2-no-fence.txt` | Prompt effect | Done: 3/20 |
| 3 | `run-203-qwen35-9b-prompt-v1` | `qwen3.5:9b-q4_K_M` | `translate-v1.txt` | Newer model, raw prompt | Done: 0/20 |
| 4 | `run-204-qwen35-9b-prompt-v2` | `qwen3.5:9b-q4_K_M` | `translate-v2-no-fence.txt` | Newer model + prompt | Done: 1/20 |
| 5 | `run-205-gptoss20b-prompt-v1-think-low` | `gpt-oss:20b` | `translate-v1.txt` | Reasoning track (think=low, num\_predict=3000) | Partial attempt without think-level emptied on C016; rerun pending |
| 6 | `run-206-gptoss20b-prompt-v2-think-low` | `gpt-oss:20b` | `translate-v2-no-fence.txt` | Reasoning track (think=low, num\_predict=3000) | Not run |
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
| 21 | `run-410-qwen7b-qlora-r16-e3` | Tuned Qwen2.5-Coder-7B QLoRA adapter (r16, 3 epochs, 80 train pairs) | `translate-v6-full.txt` (prompt-only eval) | Fine-tuning effect vs run-810 | **Done: 9/20 (45%)**, prompt-only; run-810 was 8/20 with rag-v2 |
| 22 | `run-411-leptostuned-prompt-v6full-rag-v3-think-low` | Same adapter via Ollama GGUF (`leptos-tuned`) | `translate-v6-full.txt` + RAG v3, rag-k 4 | Tuned + RAG: apples-to-apples vs run-810 (8/20, rag-v2) | Planned |

## Prompt-cheat-sheet track (separate from v1/v2 matrix)

| Run ID | Model | Prompt | Status |
| --- | --- | --- | --- |
| `run-205-qwen35-9b-prompt-v3` | `qwen3.5:9b-q4_K_M` | `translate-v3-cheatsheet.txt` | Done 11 Dec 2026: **4/20** (C012, C016, C020, C054); signal read/write still top failure (7). Note: this reuses the 205 number planned for gpt-oss — keep the actual ID, do not rename local results. |
| `run-222-qwen35-9b-prompt-v4` | `qwen3.5:9b-q4_K_M` | `translate-v4-cheatsheet-fixed.txt` | Next. v3 had a prompt bug (`target_value(&ev)`); goldens use `event_target_value(&ev)`, fixed in v4. |
| `run-223-qwen25-coder7b-prompt-v4` | `qwen2.5-coder:7b` | `translate-v4-cheatsheet-fixed.txt` | Fair-comparison gap: v3/v4 cheat sheet has only run on Qwen3.5, so prompt effect vs model effect is confounded until the specialist coder gets the same prompt. |

Reading so far: Qwen3.5 v1 0/20 → v2 1/20 → v3 4/20, now ahead of Qwen2.5-Coder v2 3/20. Prompt bucket is doing real work; fine-tuning target remains exact signal idiom.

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

## Next commands (parked 11 Dec 2026, \~16:45 shutdown)

```bash
cd ~/Documents/LLM-engineering/react-to-leptos-training

# 1) Qwen3.5 + fixed cheat sheet v4
python3 leptos-project/run_ollama_baseline.py --model qwen3.5:9b-q4_K_M --prompt translate-v4-cheatsheet-fixed.txt --run-id run-222-qwen35-9b-prompt-v4
python3 leptos-project/grade_run.py run-222-qwen35-9b-prompt-v4
python3 leptos-project/report_run.py run-222-qwen35-9b-prompt-v4
cat leptos-project/leptos-data/results/run-222-qwen35-9b-prompt-v4/component_report.md

# 2) Same v4 prompt on the specialist coder (fair prompt-vs-model comparison)
python3 leptos-project/run_ollama_baseline.py --model qwen2.5-coder:7b --prompt translate-v4-cheatsheet-fixed.txt --run-id run-223-qwen25-coder7b-prompt-v4
python3 leptos-project/grade_run.py run-223-qwen25-coder7b-prompt-v4
python3 leptos-project/report_run.py run-223-qwen25-coder7b-prompt-v4
cat leptos-project/leptos-data/results/run-223-qwen25-coder7b-prompt-v4/component_report.md

# 3) gpt-oss reasoning track (needs patched runner with --think-level; label, don't punish thinking)
python3 leptos-project/run_ollama_baseline.py --model gpt-oss:20b --prompt translate-v1.txt --run-id run-205-gptoss20b-prompt-v1-think-low --think-level low --num-predict 3000 --smoke
```
## Current scoreboard (14 Dec 2026)

Source: `leptos-data/scoreboard.csv`, frozen held-out 20, compile@1.

| Run | Score |
| --- | ---: |
| Qwen2.5-Coder v1 / v2 / v4 | 0/20, 3/20, 4/20 |
| Qwen3.5 v1 / v2 / v3 / v4 | 0/20, 1/20, 4/20, 5/20 |
| gpt-oss v1 / v2 / v3 / v4 / v5 | 0/20, 3/20, 9/20, 9/20, 9/20 |
| Gemma 4 v1 / v2 / v3 / v4 | 0/20, 5/20, 9/20, 9/20 |
| gpt-oss v4 + RAG v0 (run-501) | 9/20 |
| gpt-oss v4 + RAG v1 (run-502) | 9/20 |
| Gemma v4 + RAG v0 (run-605) | 9/20 |
| gpt-oss v5 + RAG v1 (run-503) | **11/20** |
| Repair of run-503 failures (run-602) | 4/11 fixed, system track |

Attribution: prompt v5 alone (run-504) 9/20, v5 + RAG v1 (run-503) 11/20. Retrieval gained C042, C069, C078, lost C059.
