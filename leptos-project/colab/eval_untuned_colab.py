# %% [markdown]
# Untuned baseline eval (Colab, no Drive) — control for the Ollama-vs-Unsloth stack gap.
# Loads the BASE Qwen2.5-Coder-7B (no LoRA), prompt-only (rag-k 0), greedy,
# evaluates the frozen held-out 20. Run-id: run-414-qwen7b-colab-untuned-norag.

# %% [markdown]
# ## 1 — Install unsloth and clone the repo (main branch) into the VM.

# %%
import os, shutil, subprocess, sys, glob, json

subprocess.run([sys.executable, "-m", "pip", "install", "-q", "unsloth"], check=True)
subprocess.run(["rm", "-rf", "/content/repo"])
subprocess.run(["git", "clone", "-q", "-b", "vibe/qlora-round1-ragtrain-e237a8",
                  "https://github.com/danielphilipjohnson/react-to-leptos-training.git",
                  "/content/repo"], check=True)
ROOT = "/content/repo/leptos-project"
DATA = os.path.join(ROOT, "leptos-data")

# %% [markdown]
# ## 2 — Config: prompt-only (no RAG), greedy, 4000-token budget.

# %%
RUN_ID = "run-415-qwen7b-colab-untuned-norag"
BASE_MODEL = "unsloth/Qwen2.5-Coder-7B-Instruct"
MAX_SEQ_LENGTH = 8192
PROMPT = open(os.path.join(DATA, "prompts", "translate-v6-full.txt")).read()

manifest = {
    "run_id": RUN_ID, "status": "running", "model": BASE_MODEL, "provider": "huggingface-colab-unsloth",
    "prompt_file": "leptos-data/prompts/translate-v6-full.txt", "rag_k": 0,
    "temperature": 0.0, "split": "heldout",
    "grader": "leptos-grade cargo check, leptos 0.9.0-rc2",
}
os.makedirs(os.path.join(DATA, "runs"), exist_ok=True)
manifest_path = os.path.join(DATA, "runs", f"{RUN_ID}.json")
with open(manifest_path, "w") as f:
    json.dump(manifest, f, indent=2)
print("manifest:", manifest_path)

# %% [markdown]
# ## 3 — Load the BASE model, 4-bit, no adapter.

# %%
from unsloth import FastLanguageModel
model, tokenizer = FastLanguageModel.from_pretrained(
    model_name=BASE_MODEL, max_seq_length=MAX_SEQ_LENGTH, load_in_4bit=True)
FastLanguageModel.for_inference(model)

# %% [markdown]
# ## 4 — Generate the held-out 20 (prompt-only, greedy, resume-safe).

# %%
import torch

OUT_DIR = os.path.join(DATA, "results", RUN_ID)
EVAL_DIR = os.path.join(DATA, "eval_set20")
os.makedirs(OUT_DIR, exist_ok=True)
os.makedirs(EVAL_DIR, exist_ok=True)

heldout = sorted(
    json.load(open(p))["id"]
    for p in glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))
    if json.load(open(p))["split"] == "heldout"
)
for cid in heldout:
    dst = os.path.join(EVAL_DIR, f"{cid}.tsx")
    if not os.path.exists(dst):
        shutil.copyfile(os.path.join(DATA, "pairs", cid, "App.tsx"), dst)

def generate(react_src: str) -> str:
    messages = [{"role": "system", "content": PROMPT}, {"role": "user", "content": react_src}]
    inputs = tokenizer.apply_chat_template(messages, tokenize=True,
                                           add_generation_prompt=True,
                                           return_tensors="pt").to(model.device)
    with torch.no_grad():
        out = model.generate(inputs, max_new_tokens=4000, do_sample=False,
                             pad_token_id=tokenizer.eos_token_id)
    text = tokenizer.decode(out[0][inputs.shape[1]:], skip_special_tokens=True)
    # strip markdown fences if present (same as run_ollama_baseline.py)
    if text.strip().startswith("```"):
        text = text.strip().strip("`")
        if text.lower().startswith("rust"):
            text = text[4:]
    return text.strip() + "\n"

for path in sorted(glob.glob(os.path.join(EVAL_DIR, "*.tsx"))):
    name = os.path.splitext(os.path.basename(path))[0]
    out_path = os.path.join(OUT_DIR, f"{name}.rs")
    if os.path.exists(out_path):
        continue
    open(out_path, "w").write(generate(open(path).read()))
    print(name, "done")

manifest["status"] = "done"
with open(manifest_path, "w") as f:
    json.dump(manifest, f, indent=2)
print("grade with: python3 leptos-project/grade_run.py", RUN_ID)

# %% [markdown]
# ## 5 — Download results as a zip for the repo.

# %%
stage = "/content/run-415-results"
os.makedirs(os.path.join(stage, "runs"), exist_ok=True)
os.makedirs(os.path.join(stage, "results"), exist_ok=True)
shutil.copyfile(manifest_path, os.path.join(stage, "runs", f"{RUN_ID}.json"))
shutil.copytree(OUT_DIR, os.path.join(stage, "results", RUN_ID))
shutil.make_archive("/content/run-415-results", "zip", stage)
from google.colab import files
files.download("/content/run-415-results.zip")
