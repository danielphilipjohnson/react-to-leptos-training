# React → Leptos Translator — QLoRA Fine-Tuning Project

A measured fine-tuning project: teach an open 7B coding model to translate **React (TSX) components into Leptos (Rust/WASM) components**, scored objectively by a compiler-gated evaluation rig.

- **Task:** single-component translation, React/JSX → Leptos `0.9.0-rc2` (CSR)
- **Grading:** every model output is dropped into a pinned grading crate and must pass `cargo check` — compile rate is the primary metric, with per-tier breakdowns and a categorized failure list
- **Comparison:** frozen held-out set, identical pinned prompt, temperature 0, for every run — rows in `scoreboard.csv` are directly comparable

## Repository layout

```
leptos-project/
├── leptos-grade/            # grading crate (leptos 0.9.0-rc2); each output lands in src/graded.rs -> cargo check
├── leptos-data/
│   ├── golden_version.txt   # pinned golden-set version
│   ├── scoreboard.csv       # append-only, one row per (pair, run)
│   ├── prompts/translate-v1.txt   # pinned prompt — identical for all runs
│   ├── pairs/C001..C146/    # 146 pairs: App.tsx + lib.rs + pair.json (126 train / 20 held-out, frozen)
│   ├── runs/                # one manifest per run (written before generation)
│   └── results/             # model outputs + per-run summary.json
├── run_baseline.py          # local baseline generation (Ollama)
├── grade_run.py             # cargo-check grading -> scoreboard + summary
├── verify_goldens.py        # cargo-check all 146 golden lib.rs files
├── dataset_metadata.py      # migrate, validate, and analyse pair metadata
├── behaviour_harness.py     # v0 behaviour checks (static regex) for held-out 20
├── behaviour_v1.py          # v1 behaviour harness: native SSR execution + structured specs
├── leptos-behaviour/        # v1 execution crate (leptos ssr feature; see docs/BEHAVIOUR_V1.md)
├── rag/                     # RAG v0: build_rag_index.py + rag_query.py over book chunks + 80 train pairs
│   └── leptos-data/rag/     # index-v0.json, manifest.json, book/ (vendored Leptos book chapters)
└── colab/
    ├── baseline_colab.py    # Colab baseline runner (HF/unsloth, greedy)
    └── train_qlora_colab.py # Colab QLoRA training + tuned eval (run-003)
```

## Corpus

146 handwritten pairs (`pairs/C001`–`C146`), each with a React source, a gate-verified Leptos golden, and a manifest (`pair.json`: tier, tags, normalized concepts, difficulty, split, verification, compiler pin, behaviour-test spec, translation notes). The 20 held-out pairs (frozen 2026-12-08, tiers T1–T5) are the referee; the 126 train pairs are never evaluated on. All 146 goldens pass `cargo check` against leptos `0.9.0-rc2`.

## Quickstart

```bash
# 1. Verify the goldens pass the gate (expected 146/146)
python3 leptos-project/verify_goldens.py
cat leptos-project/leptos-data/results/golden-v1-verify/summary.json

# 2. Baseline run-001: gpt-oss:20b via local Ollama
python3 leptos-project/run_baseline.py run-001-baseline-gptoss20b
python3 leptos-project/grade_run.py run-001-baseline-gptoss20b

# 3. Baseline run-002: untuned Qwen2.5-Coder-7B in Colab
#    upload leptos-project/ to MyDrive, run colab/baseline_colab.py cell by cell

# 4. Tuned run-003: QLoRA on the 80 train pairs (Colab)
#    colab/train_qlora_colab.py  (set HF_TOKEN secret + HF repo placeholders)

# 5. Behaviour check a graded run (static structural checks vs App.tsx;
#    goldens sanity check: python3 leptos-project/behaviour_harness.py --goldens)
python3 leptos-project/behaviour_harness.py run-701-gptoss20b-prompt-v5-rag-v2-think-low
#    optional LLM judge of the NL behaviour spec: add --judge --model gpt-oss:20b

# 5b. Behaviour v1: execute the real component code (native SSR render) and
#     assert structured specs. Goldens sanity: 17 pass / 3 deferred (async+context).
#     See leptos-project/docs/BEHAVIOUR_V1.md for scope and the v2 browser plan.
python3 leptos-project/behaviour_v1.py --goldens
python3 leptos-project/behaviour_v1.py run-701-gptoss20b-prompt-v5-rag-v2-think-low

# 6. Local prompt-iteration UI (Gradio): paste TSX, pick prompt/RAG, generate + grade inline
#    see leptos-project/docs/GRADIO_APP.md
python3 leptos-project/gradio_app.py
```

## Dataset metadata

Pair manifests include normalized `concepts`, `difficulty`, `verified`, and `compiler_version` alongside the original tags. Migrate new pairs, validate the corpus, or generate split-aware concept/difficulty coverage reports:

```bash
python3 leptos-project/dataset_metadata.py migrate
python3 leptos-project/dataset_metadata.py check
python3 leptos-project/dataset_metadata.py report
```

See [the metadata schema](leptos-project/docs/DATASET_SCHEMA.md) for the taxonomy, mapping rules, and current train/held-out coverage gaps.

## Scoreboard

`leptos-data/scoreboard.csv` is append-only: one row per `(pair_id, run_id)` with compile status; each run also gets `results/<run_id>/summary.json` with overall and per-tier compile rates plus the failure list. Run manifests in `leptos-data/runs/` record model, prompt version, temperature, and golden-set version at run start. Run ID naming convention (reserved blocks 2xx/5xx/6xx/7xx/8xx/9xx): see [leptos-project/docs/RUN_MATRIX.md](leptos-project/docs/RUN_MATRIX.md).

## Status

Corpus and harness are complete and gate-verified; baselines and the first tuned run are the remaining execution steps (see open issues). Planned next phases: behaviour-test harness, synthetic pair amplification (1k–5k pairs), and a shipped GGUF demo with a model card.

## License

Code and dataset are provided for evaluation/training of this project; model artifacts pushed to HuggingFace follow the base model's license (Qwen2.5-Coder: Apache-2.0).
