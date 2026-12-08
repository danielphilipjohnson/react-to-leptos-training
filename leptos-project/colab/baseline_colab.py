# %% [markdown]
# Baseline run notebook (Colab) — React -> Leptos translator eval on the held-out 20.
# Upload this file's cells into a Colab notebook (or save as .ipynb), put the
# `leptos-project/` folder in MyDrive, then run top to bottom.
# Every run uses the SAME pinned prompt (prompts/translate-v1.txt) and
# temperature 0 / greedy decoding so scoreboard rows stay comparable.

# %%
"Mount Google Drive and set paths. Expects MyDrive/leptos-project from the repo."
from google.colab import drive
drive.mount("/content/drive")

import os
ROOT = "/content/drive/MyDrive/leptos-project"
DATA = os.path.join(ROOT, "leptos-data")
GRADE = os.path.join(ROOT, "leptos-grade")
assert os.path.isdir(DATA), f"leptos-data not found under {ROOT} — upload leptos-project/ to Drive first"

# %% [markdown]
# ## Config — one run = one model + one run_id. Manifest is written before generation.

# %%
import json, glob

RUN_ID = "run-002-baseline-qwen7b-untuned"   # e.g. run-001-baseline-gptoss20b, run-003-baseline-qwen7b-tuned
MODEL_ID = "Qwen/Qwen2.5-Coder-7B"            # or "openai/gpt-oss-20b" if you have the VRAM
SPLIT = "heldout"
TEMPERATURE = 0.0

PROMPT = open(os.path.join(DATA, "prompts", "translate-v1.txt")).read()
OUT_DIR = os.path.join(DATA, "results", RUN_ID)
os.makedirs(OUT_DIR, exist_ok=True)

manifest = {
    "run_id": RUN_ID,
    "status": "running",
    "model": MODEL_ID,
    "provider": "huggingface-colab",
    "prompt_file": "leptos-data/prompts/translate-v1.txt",
    "temperature": TEMPERATURE,
    "split": SPLIT,
    "grader": "leptos-grade cargo check, leptos 0.9.0-rc2",
    "golden_set_version": open(os.path.join(DATA, "golden_version.txt")).read().strip(),
}
manifest_path = os.path.join(DATA, "runs", f"{RUN_ID}.json")
with open(manifest_path, "w") as f:
    json.dump(manifest, f, indent=2)
print("manifest:", manifest_path)

heldout = sorted(
    json.loads(open(p))["id"]
    for p in glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))
    if json.loads(open(p))["split"] == SPLIT
)
print(f"{len(heldout)} held-out pairs:", heldout)

# %% [markdown]
# ## Install deps and load the model (bf16, greedy).

# %%
import subprocess, sys
subprocess.run([sys.executable, "-m", "pip", "install", "-q", "--upgrade",
                "transformers", "accelerate", "torch"], check=True)

import torch
from transformers import AutoModelForCausalLM, AutoTokenizer

tokenizer = AutoTokenizer.from_pretrained(MODEL_ID)
model = AutoModelForCausalLM.from_pretrained(
    MODEL_ID,
    torch_dtype=torch.bfloat16,
    device_map="auto",
)
model.eval()

# %% [markdown]
# ## Generate — resume-safe: existing outputs are skipped.

# %%
def generate(react_src: str) -> str:
    messages = [
        {"role": "system", "content": PROMPT},
        {"role": "user", "content": react_src},
    ]
    inputs = tokenizer.apply_chat_template(
        messages, add_generation_prompt=True, return_tensors="pt"
    ).to(model.device)
    with torch.no_grad():
        out = model.generate(
            inputs,
            max_new_tokens=1024,
            do_sample=False,          # temperature 0 == greedy
            temperature=TEMPERATURE if TEMPERATURE > 0 else None,
            pad_token_id=tokenizer.eos_token_id,
        )
    return tokenizer.decode(out[0][inputs.shape[1]:], skip_special_tokens=True)

for cid in heldout:
    out_path = os.path.join(OUT_DIR, f"{cid}.rs")
    if os.path.exists(out_path):
        continue
    react = open(os.path.join(DATA, "pairs", cid, "App.tsx")).read()
    answer = generate(react)
    open(out_path, "w").write(answer)
    print(cid, "done", len(answer), "chars")

# %% [markdown]
# ## Grade — install Rust once, then `cargo check` each output in leptos-grade.

# %%
import shutil, subprocess

if shutil.which("cargo") is None:
    subprocess.run(
        "curl -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal",
        shell=True, check=True,
    )
    os.environ["PATH"] = os.path.expanduser("~/.cargo/bin") + ":" + os.environ["PATH"]

GRADED = os.path.join(GRADE, "src", "graded.rs")
SCOREBOARD = os.path.join(DATA, "scoreboard.csv")

per_tier = {}
for cid in heldout:
    out_path = os.path.join(OUT_DIR, f"{cid}.rs")
    if not os.path.exists(out_path):
        print(cid, "SKIP (no output)")
        continue
    meta = json.loads(open(os.path.join(DATA, "pairs", cid, "pair.json")))
    open(GRADED, "w").write(open(out_path).read())
    proc = subprocess.run(
        ["cargo", "check", "--quiet"], cwd=GRADE, capture_output=True
    )
    ok = proc.returncode == 0
    tier = meta["tier"]
    per_tier.setdefault(tier, [0, 0])
    per_tier[tier][1] += 1
    if ok:
        per_tier[tier][0] += 1
    with open(SCOREBOARD, "a", newline="") as f:
        import csv
        csv.writer(f).writerow([cid, RUN_ID, "pass" if ok else "fail", "", 1 if ok else 0, ""])
    print(cid, tier, "pass" if ok else "FAIL")

total_ok = sum(v[0] for v in per_tier.values())
total = sum(v[1] for v in per_tier.values())
print(f"overall: {total_ok}/{total} ({100.0 * total_ok / max(total, 1):.1f}%)")
for tier in sorted(per_tier):
    ok, n = per_tier[tier]
    print(f"  {tier}: {ok}/{n} ({100.0 * ok / n:.1f}%)")

manifest["status"] = "done"
with open(manifest_path, "w") as f:
    json.dump(manifest, f, indent=2)
print("scoreboard rows appended to", SCOREBOARD)
