#!/usr/bin/env bash
set -u

cd "$HOME/Documents/LLM-engineering/react-to-leptos-training" || exit 1

run_one() {
  local model="$1"
  local prompt="$2"
  local run_id="$3"

  echo
  echo "============================================================"
  echo "$run_id"
  echo "model:  $model"
  echo "prompt: $prompt"
  echo "============================================================"

  echo "--- smoke C001 ---"
  python3 leptos-project/run_ollama_baseline.py \
    --model "$model" \
    --prompt "$prompt" \
    --run-id "$run_id" \
    --smoke || return 1
  cat "leptos-project/leptos-data/results/${run_id}-smoke-c001/C001.rs"

  echo
  echo "--- full held-out 20 ---"
  python3 leptos-project/run_ollama_baseline.py \
    --model "$model" \
    --prompt "$prompt" \
    --run-id "$run_id" || return 1

  python3 leptos-project/grade_run.py "$run_id" || return 1
  python3 leptos-project/report_run.py "$run_id" || return 1
  cat "leptos-project/leptos-data/results/${run_id}/component_report.md"
}

# Qwen3.5 9B
run_one "qwen3.5:9b-q4_K_M" "translate-v1.txt" "run-203-qwen35-9b-prompt-v1" || exit 1
run_one "qwen3.5:9b-q4_K_M" "translate-v2-no-fence.txt" "run-204-qwen35-9b-prompt-v2" || exit 1

# gpt-oss 20B
run_one "gpt-oss:20b" "translate-v1.txt" "run-205-gptoss20b-prompt-v1" || exit 1
run_one "gpt-oss:20b" "translate-v2-no-fence.txt" "run-206-gptoss20b-prompt-v2" || exit 1

# GLM-4.7 Flash
run_one "glm-4.7-flash:latest" "translate-v1.txt" "run-207-glm47-flash-prompt-v1" || exit 1
run_one "glm-4.7-flash:latest" "translate-v2-no-fence.txt" "run-208-glm47-flash-prompt-v2" || exit 1

# Devstral 2, large/slow
run_one "devstral-2:latest" "translate-v1.txt" "run-209-devstral2-prompt-v1" || exit 1
run_one "devstral-2:latest" "translate-v2-no-fence.txt" "run-210-devstral2-prompt-v2" || exit 1

# Qwen3.8 27B
run_one "qwen3.8:27b" "translate-v1.txt" "run-211-qwen38-27b-prompt-v1" || exit 1
run_one "qwen3.8:27b" "translate-v2-no-fence.txt" "run-212-qwen38-27b-prompt-v2" || exit 1

echo
echo "All local matrix runs 203-212 complete."
