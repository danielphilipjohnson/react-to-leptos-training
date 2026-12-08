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

import os, shutil
ROOT = "/content/drive/MyDrive/leptos-project"
DATA = os.path.join(ROOT, "leptos-data")
GRADE = os.path.join(ROOT, "leptos-grade")
assert os.path.isdir(DATA), f"leptos-data not found under {ROOT} — upload leptos-project/ to Drive first"

# %% [markdown]
# ## Config — one run = one model + one run_id. Manifest is written before generation.

# %%
import json, glob

RUN_ID = "run-002-baseline-qwen7b-untuned"   # e.g. run-001-baseline-gptoss20b, run-003-baseline-qwen7b-tuned
MODEL_ID = "unsloth/Qwen2.5-Coder-7B-Instruct"  # 4-bit inference; untuned baseline only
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
    json.load(open(p))["id"]
    for p in glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))
    if json.load(open(p))["split"] == SPLIT
)
print(f"{len(heldout)} held-out pairs:", heldout)

# %% [markdown]
# ## Export the frozen held-out 20 to the flat eval_set20/ folder the Task 1
# ## cell layout expects (eval_set20/<ID>.tsx), then load the model.

# %%
EVAL_DIR = os.path.join(DATA, "eval_set20")
os.makedirs(EVAL_DIR, exist_ok=True)
for cid in heldout:
    src = os.path.join(DATA, "pairs", cid, "App.tsx")
    dst = os.path.join(EVAL_DIR, f"{cid}.tsx")
    if not os.path.exists(dst):
        shutil.copyfile(src, dst)
print(f"eval_set20 ready: {len(os.listdir(EVAL_DIR))} tsx files")

# %% [markdown]
# ## Install deps and load the BASE model, 4-bit, NO LoRA attached (untuned baseline).

# %%
import subprocess, sys
subprocess.run([sys.executable, "-m", "pip", "install", "-q", "unsloth"], check=True)
from huggingface_hub import login
login()

import torch
from unsloth import FastLanguageModel

model, tokenizer = FastLanguageModel.from_pretrained(
    model_name=MODEL_ID,
    max_seq_length=4096,
    load_in_4bit=True,
)
FastLanguageModel.for_inference(model)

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
    gen_kwargs = {
        "max_new_tokens": 1024,
        "pad_token_id": tokenizer.eos_token_id,
    }
    if TEMPERATURE > 0:
        gen_kwargs["do_sample"] = True
        gen_kwargs["temperature"] = TEMPERATURE
    else:
        gen_kwargs["do_sample"] = False
    with torch.no_grad():
        out = model.generate(inputs, **gen_kwargs)
    return tokenizer.decode(out[0][inputs.shape[1]:], skip_special_tokens=True)

for path in sorted(glob.glob(os.path.join(EVAL_DIR, "*.tsx"))):
    name = os.path.splitext(os.path.basename(path))[0]
    out_path = os.path.join(OUT_DIR, f"{name}.rs")
    if os.path.exists(out_path):
        continue
    react = open(path).read()
    answer = generate(react)
    open(out_path, "w").write(answer)
    print(name, "done", len(answer), "chars")

# %% [markdown]
# ## Grade — install Rust once, then `cargo check` each output in leptos-grade.

# %%
import csv, subprocess

if shutil.which("cargo") is None:
    subprocess.run(
        "curl -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal",
        shell=True, check=True,
    )
    os.environ["PATH"] = os.path.expanduser("~/.cargo/bin") + ":" + os.environ["PATH"]

GRADED = os.path.join(GRADE, "src", "graded.rs")
SCOREBOARD = os.path.join(DATA, "scoreboard.csv")
GOLDEN = os.path.join(DATA, "pairs", "C001", "lib.rs")

existing = set()
if os.path.exists(SCOREBOARD):
    with open(SCOREBOARD, newline="") as f:
        for row in csv.reader(f):
            if row and row[0] != "pair_id":
                existing.add((row[0], row[1]))

per_tier = {}
failures = []
for cid in heldout:
    out_path = os.path.join(OUT_DIR, f"{cid}.rs")
    if not os.path.exists(out_path):
        print(cid, "SKIP (no output)")
        continue
    if (cid, RUN_ID) in existing:
        print(cid, "skip (already in scoreboard)")
        continue
    meta = json.load(open(os.path.join(DATA, "pairs", cid, "pair.json")))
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
    else:
        err = proc.stderr.decode(errors="replace").strip().splitlines()
        failures.append({"pair_id": cid, "tier": tier,
                         "error": next((l for l in err if l.startswith("error")), "")})
    with open(SCOREBOARD, "a", newline="") as f:
        csv.writer(f).writerow([cid, RUN_ID, "pass" if ok else "fail", "", 1 if ok else 0, ""])
    print(cid, tier, "pass" if ok else "FAIL")

graded_any = any((cid, RUN_ID) not in existing and os.path.exists(os.path.join(OUT_DIR, f"{cid}.rs")) for cid in heldout)
open(GRADED, "w").write(open(GOLDEN).read())

if not graded_any:
    print("nothing new to grade; scoreboard and summary unchanged")
else:
    total_ok = sum(v[0] for v in per_tier.values())
    total = sum(v[1] for v in per_tier.values())
    summary = {
        "run_id": RUN_ID,
        "overall": f"{total_ok}/{total}",
        "compile_pct": round(100.0 * total_ok / max(total, 1), 1),
        "per_tier": {t: {"pass": ok, "total": n, "pct": round(100.0 * ok / n, 1)}
                     for t, (ok, n) in sorted(per_tier.items())},
        "failures": failures,
    }
    with open(os.path.join(OUT_DIR, "summary.json"), "w") as f:
        json.dump(summary, f, indent=2)

    print(f"overall: {total_ok}/{total} ({summary['compile_pct']}%)")
    for tier in sorted(per_tier):
        ok, n = per_tier[tier]
        print(f"  {tier}: {ok}/{n} ({100.0 * ok / n:.1f}%)")

    manifest["status"] = "done"
    manifest["summary"] = summary
    with open(manifest_path, "w") as f:
        json.dump(manifest, f, indent=2)
    print("scoreboard rows appended to", SCOREBOARD)
