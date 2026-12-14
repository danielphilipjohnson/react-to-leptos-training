#!/usr/bin/env bash
# Gemma 4 background matrix: prompts v1-v4 + v4+RAG v0, frozen held-out 20.
# Usage from repo root: bash leptos-project/run_gemma4_matrix.sh
# Override model: MODEL=gemma4:12b bash leptos-project/run_gemma4_matrix.sh
set -u
cd "$(dirname "$0")/.." || exit 1
MODEL="${MODEL:-gemma4:12b}"
echo "Model: $MODEL"
ollama list | grep -q "^${MODEL%%:*}" || ollama pull "$MODEL" || exit 1

run_one() {
  local run_id="$1" prompt="$2" rag_k="$3"
  echo; echo "=== $run_id ($prompt, rag-k=$rag_k) ==="
  python3 leptos-project/run_ollama_baseline.py --model "$MODEL" --prompt "$prompt" \
    --run-id "$run_id" --num-ctx 8192 --num-predict 2048 --rag-k "$rag_k" || { echo "GENERATION FAILED: $run_id"; return; }
  python3 leptos-project/grade_run.py "$run_id" || { echo "GRADE FAILED: $run_id"; return; }
  python3 leptos-project/report_run.py "$run_id" || { echo "REPORT FAILED: $run_id"; return; }
  cat "leptos-project/leptos-data/results/$run_id/component_report.md"
}

run_one run-601-gemma4-12b-prompt-v1 translate-v1.txt 0
run_one run-602-gemma4-12b-prompt-v2 translate-v2-no-fence.txt 0
run_one run-603-gemma4-12b-prompt-v3 translate-v3-cheatsheet.txt 0
run_one run-604-gemma4-12b-prompt-v4 translate-v4-cheatsheet-fixed.txt 0
run_one run-605-gemma4-12b-prompt-v4-rag-v0 translate-v4-cheatsheet-fixed.txt 3
echo; echo "DONE. Compare run-604 vs run-605 for RAG effect."
