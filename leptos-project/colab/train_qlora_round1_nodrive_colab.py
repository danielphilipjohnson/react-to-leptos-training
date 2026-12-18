# %% [markdown]
# QLoRA fine-tune notebook (Colab) — React -> Leptos translator, Qwen2.5-Coder-7B.
# Generic config only: set HF_TOKEN in Colab secrets (or env) and replace the
# danielphilj placeholders before pushing. Run cells top to bottom.
# No Drive: clone the repo in-VM; adapter is pushed to HF Hub, results downloadable as zip.

# %% [markdown]
# ## 1 — Setup: install deps, log in to HuggingFace (token from secrets/env, never inline).

# %%
import os, shutil, subprocess, sys

for pkg in ["unsloth", "trl", "datasets", "accelerate", "bitsandbytes"]:
    subprocess.run([sys.executable, "-m", "pip", "install", "-q", pkg], check=True)

from huggingface_hub import login

# Colab secrets are NOT env vars by default: load via userdata, then export.
from google.colab import userdata
_hf_token = os.environ.get("HF_TOKEN") or userdata.get("HF_TOKEN")
if not _hf_token:
    raise RuntimeError("Set HF_TOKEN in Colab secrets (or env) before running this notebook")
os.environ["HF_TOKEN"] = _hf_token
login(token=_hf_token)

# %% [markdown]
# ## 2 — Clone the repo (PR branch) into the VM; no Drive needed.
# Results/checkpoints live in the VM session; the adapter is pushed to the
# HF Hub at the end and results can be downloaded as a zip (last cell).

# %%
import subprocess
subprocess.run(["git", "clone", "-q", "-b", "vibe/qlora-colab-fixes-e237a8",
                  "https://github.com/danielphilipjohnson/react-to-leptos-training.git",
                  "/content/repo"], check=True)
ROOT = "/content/repo/leptos-project"
DATA = os.path.join(ROOT, "leptos-data")
DRIVE_OUT = "/content/leptos-lora"
os.makedirs(DRIVE_OUT, exist_ok=True)

# %% [markdown]
# ## 3 — Config. RUN_ID encodes the recipe; HF repos are placeholders.

# %%
RUN_ID = "run-420-qwen7b-qlora-r16-e3-ragtrain"
BASE_MODEL = "unsloth/Qwen2.5-Coder-7B-Instruct"
HF_ADAPTER_REPO = "danielphilj/leptos-translator-lora"
HF_GGUF_REPO = "danielphilj/leptos-translator-gguf"

LORA_R = 16
LORA_ALPHA = 32
LORA_DROPOUT = 0.05
EPOCHS = 3
LR = 2e-4
MAX_SEQ_LENGTH = 8192

PROMPT = open(os.path.join(DATA, "prompts", "translate-v6-full.txt")).read()
GOLDEN_VERSION = open(os.path.join(DATA, "golden_version.txt")).read().strip()

# %% [markdown]
# ## 4 — Write the run manifest FIRST (append-only history rule), then build
# ## pairs.jsonl from the train split: system = pinned prompt, user = App.tsx,
# ## completion = golden lib.rs.

# %%
import glob, json, datetime

train = sorted(
    p for p in glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))
    if json.load(open(p))["split"] == "train"
)
print(f"{len(train)} train pairs")

jsonl_path = os.path.join(DATA, "pairs.jsonl")

# RAG-in-training: retrieve top-k docs per pair (excluding its own golden) and
# append the SAME context block format used at inference time.
sys.path.insert(0, os.path.join(ROOT, "rag"))
import retrieve  # leptos-project/rag/retrieve.py (dispatches v1/v2/v3)
RAG_INDEX = os.path.join(DATA, "rag", "index-v3.json")
_index = retrieve.load_index(RAG_INDEX)

def rag_block(react_src: str, own_pair_id: str, k: int = 4) -> str:
    # same retrieval + formatting as inference time; exclude the pair's own golden
    formatted, _chunks = retrieve.retrieve_context(_index, react_src, k=k, exclude_pair_id=own_pair_id)
    return formatted

with open(jsonl_path, "w") as f:
    for p in train:
        meta = json.load(open(p))
        cid = meta["id"]
        react = open(os.path.join(DATA, "pairs", cid, "App.tsx")).read()
        leptos = open(os.path.join(DATA, "pairs", cid, "lib.rs")).read()
        system = PROMPT + "\n\n# Retrieved context\n" + rag_block(react, cid)
        f.write(json.dumps({"messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": react},
            {"role": "assistant", "content": leptos},
        ]}) + "\n")
print("dataset:", jsonl_path)

manifest = {
    "run_id": RUN_ID,
    "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "base_model": BASE_MODEL,
    "golden_set_version": GOLDEN_VERSION,
    "prompt_file": "leptos-data/prompts/translate-v6-full.txt",
    "config": {"r": LORA_R, "alpha": LORA_ALPHA, "epochs": EPOCHS, "lr": LR,
               "lora_dropout": LORA_DROPOUT, "max_seq_length": MAX_SEQ_LENGTH,
               "n_train_pairs": len(train)},
    "split": "train",
    "status": "running",
}
os.makedirs(os.path.join(DATA, "runs"), exist_ok=True)
manifest_path = os.path.join(DATA, "runs", f"{RUN_ID}.json")
with open(manifest_path, "w") as f:
    json.dump(manifest, f, indent=2)
print("manifest:", manifest_path)

# %% [markdown]
# ## 5 — Load the base model in 4-bit (frozen base; only LoRA matrices train).

# %%
from unsloth import FastLanguageModel

model, tokenizer = FastLanguageModel.from_pretrained(
    model_name=BASE_MODEL,
    max_seq_length=MAX_SEQ_LENGTH,
    load_in_4bit=True,
)

# %% [markdown]
# ## 6 — Attach LoRA adapters.

# %%
model = FastLanguageModel.get_peft_model(
    model,
    r=LORA_R,
    lora_alpha=LORA_ALPHA,
    lora_dropout=LORA_DROPOUT,
    target_modules=["q_proj", "k_proj", "v_proj", "o_proj",
                    "gate_proj", "up_proj", "down_proj"],
)

# %% [markdown]
# ## 7 — Train. Checkpoints go to /content/leptos-lora every 50 steps
# ## (VM-local: resume works within one session; across sessions restart from scratch).

# %%
import inspect
from datasets import load_dataset
from trl import SFTTrainer, SFTConfig

dataset = load_dataset("json", data_files=jsonl_path, split="train")

trainer_kwargs = {"model": model, "train_dataset": dataset}
if "processing_class" in inspect.signature(SFTTrainer.__init__).parameters:
    trainer_kwargs["processing_class"] = tokenizer
else:
    trainer_kwargs["tokenizer"] = tokenizer

trainer_kwargs["args"] = SFTConfig(
    per_device_train_batch_size=2,
    gradient_accumulation_steps=8,
    num_train_epochs=EPOCHS,
    learning_rate=LR,
    lr_scheduler_type="cosine",
    warmup_ratio=0.03,
    logging_steps=10,
    save_steps=50,
    output_dir=DRIVE_OUT,
    fp16=True,
    report_to="none",
)
trainer = SFTTrainer(**trainer_kwargs)

checkpoints = glob.glob(os.path.join(DRIVE_OUT, "checkpoint-*"))
trainer.train(resume_from_checkpoint=bool(checkpoints))

# %% [markdown]
# ## 8 — Smoke test BEFORE pushing anything: translate the C001 counter.

# %%
import torch

FastLanguageModel.for_inference(model)
smoke = open(os.path.join(DATA, "pairs", "C001", "App.tsx")).read()
messages = [{"role": "system", "content": PROMPT}, {"role": "user", "content": smoke}]
inputs = tokenizer.apply_chat_template(messages, tokenize=True,
                                       add_generation_prompt=True,
                                       return_tensors="pt").to("cuda")
with torch.no_grad():
    out = model.generate(input_ids=inputs, max_new_tokens=512,
                         do_sample=False, pad_token_id=tokenizer.eos_token_id)
print(tokenizer.decode(out[0][inputs.shape[1]:], skip_special_tokens=True))

# %% [markdown]
# ## 9 — Save the clean adapter to Drive (insurance), then push to the Hub.

# %%
adapter_dir = os.path.join(DRIVE_OUT, "adapter")
model.save_pretrained(adapter_dir)
tokenizer.save_pretrained(adapter_dir)

model.push_to_hub(HF_ADAPTER_REPO)
tokenizer.push_to_hub(HF_ADAPTER_REPO)
model.push_to_hub_gguf(HF_GGUF_REPO, tokenizer, quantization_method="q4_k_m")

manifest["status"] = "trained"
with open(manifest_path, "w") as f:
    json.dump(manifest, f, indent=2)

# %% [markdown]
# ## 10 — Eval phase: generate the tuned run over the frozen held-out 20 with
# ## the same pinned prompt, greedy (temp 0), resume-safe. Grade afterwards
# ## with the same cargo-check grader as the baselines.

# %%
OUT_DIR = os.path.join(DATA, "results", RUN_ID)
EVAL_DIR = os.path.join(DATA, "eval_set20")
os.makedirs(OUT_DIR, exist_ok=True)
os.makedirs(EVAL_DIR, exist_ok=True)

heldout = sorted(
    p for p in glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))
    if json.load(open(p))["split"] == "heldout"
)
for meta_path in heldout:
    cid = json.load(open(meta_path))["id"]
    dst = os.path.join(EVAL_DIR, f"{cid}.tsx")
    if not os.path.exists(dst):
        shutil.copyfile(os.path.join(DATA, "pairs", cid, "App.tsx"), dst)

def generate(react_src: str) -> str:
    messages = [{"role": "system", "content": PROMPT},
                {"role": "user", "content": react_src}]
    inputs = tokenizer.apply_chat_template(messages, tokenize=True,
                                           add_generation_prompt=True,
                                           return_tensors="pt").to(model.device)
    with torch.no_grad():
        out = model.generate(inputs, max_new_tokens=4000, do_sample=False,
                             pad_token_id=tokenizer.eos_token_id)
    return tokenizer.decode(out[0][inputs.shape[1]:], skip_special_tokens=True)

for path in sorted(glob.glob(os.path.join(EVAL_DIR, "*.tsx"))):
    name = os.path.splitext(os.path.basename(path))[0]
    out_path = os.path.join(OUT_DIR, f"{name}.rs")
    if os.path.exists(out_path):
        continue
    open(out_path, "w").write(generate(open(path).read()))
    print(name, "done")

# %%
manifest["status"] = "done"
with open(manifest_path, "w") as f:
    json.dump(manifest, f, indent=2)
print("grade with: python3 leptos-project/grade_run.py", RUN_ID)

# %% [markdown]
# ## 11 — Download results (manifest, eval outputs, summary) as a zip for the repo.

# %%
import shutil, glob as _glob
stage = "/content/run-410-results"
os.makedirs(os.path.join(stage, "runs"), exist_ok=True)
os.makedirs(os.path.join(stage, "results"), exist_ok=True)
shutil.copyfile(manifest_path, os.path.join(stage, "runs", f"{RUN_ID}.json"))
res = os.path.join(OUT_DIR)
if os.path.isdir(res):
    shutil.copytree(res, os.path.join(stage, "results", RUN_ID))
shutil.make_archive("/content/run-410-results", "zip", stage)
from google.colab import files
files.download("/content/run-410-results.zip")
