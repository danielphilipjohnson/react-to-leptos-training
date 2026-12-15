#!/usr/bin/env python3
"""Local Gradio UI for fast prompt iteration: paste React TSX -> Leptos -> grade.

Reuses the same prompt files, RAG indexes, Ollama endpoint, and leptos-grade
cargo gate as run_ollama_baseline.py. This is a prompt-iteration tool, not a
graded run: log rows go to leptos-data/results/ui_attempts.csv with run-debug-*
style labels, never into scoreboard.csv.

Run:  pip install gradio requests
      python3 leptos-project/gradio_app.py
"""
import csv
import datetime
import glob
import hashlib
import json
import os
import subprocess
import sys

import requests

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")
ENDPOINT = "http://localhost:11434/api/chat"
TAGS_ENDPOINT = "http://localhost:11434/api/tags"
GRADED = os.path.join(ROOT, "leptos-grade", "src", "graded.rs")
GOLDEN = os.path.join(DATA, "pairs", "C001", "lib.rs")
LOG = os.path.join(DATA, "results", "ui_attempts.csv")
sys.path.insert(0, os.path.join(ROOT, "rag"))

REMINDER = ("Constraints: only `use leptos::prelude::*;` (+ `std::time::Duration` for timers). "
            "Clone any value used in more than one move closure. if/else branches must return "
            "the same type. Do not shadow outer variables. Output raw Rust only.")


def list_prompts():
    return sorted(os.path.basename(p) for p in glob.glob(os.path.join(DATA, "prompts", "*.txt")))


def list_rag_options():
    opts = ["none (rag-k 0)"]
    for name in ("index-v0.json", "index-v1.json", "index-v2.json"):
        p = os.path.join(DATA, "rag", name)
        if os.path.exists(p):
            opts.append(name)
    return opts


def list_models():
    try:
        tags = requests.get(TAGS_ENDPOINT, timeout=10).json()
        return [m.get("name") for m in tags.get("models", [])] or ["gpt-oss:20b"]
    except Exception:
        return ["gpt-oss:20b"]


def thinking_models():
    try:
        tags = requests.get(TAGS_ENDPOINT, timeout=10).json()
        return {m.get("name") for m in tags.get("models", [])
                if "thinking" in (m.get("capabilities") or [])}
    except Exception:
        return set()


def list_pairs():
    pairs = []
    for p in sorted(glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))):
        meta = json.load(open(p))
        if meta.get("split") == "heldout":
            pairs.append(meta["id"])
    return pairs


_INDEX_CACHE = {}


def get_index(name):
    if name not in _INDEX_CACHE:
        from retrieve import load_index
        _INDEX_CACHE[name] = load_index(os.path.join(DATA, "rag", name))
    return _INDEX_CACHE[name]


def generate(tsx, pair_id, prompt_file, rag_choice, rag_k, model, think_level, num_ctx):
    if not tsx.strip():
        return "paste a React component first", ""
    prompt = open(os.path.join(DATA, "prompts", prompt_file)).read()
    system = prompt
    if rag_choice != "none (rag-k 0)" and rag_k > 0:
        from retrieve import retrieve_context
        idx = get_index(rag_choice)
        context, _ = retrieve_context(idx, tsx, k=rag_k, exclude_pair_id=pair_id or None)
        system = f"{prompt}\n\n{context}"
    payload = {
        "model": model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": tsx + "\n\n" + REMINDER},
        ],
        "stream": False,
        "options": {"temperature": 0.0, "seed": 42, "num_ctx": num_ctx, "num_predict": 3000},
    }
    # Ollama 400s if `think` is sent to a model without the "thinking" capability
    if think_level and model in thinking_models():
        payload["think"] = think_level
    resp = requests.post(ENDPOINT, json=payload, timeout=600)
    if resp.status_code != 200:
        raise RuntimeError(f"Ollama {resp.status_code}: {resp.text[:300]}")
    answer = resp.json()["message"].get("content") or ""
    return answer, ""


def grade(rust):
    if not rust.strip():
        return "nothing to grade"
    with open(GRADED, "w") as f:
        f.write(rust)
    proc = subprocess.run(["cargo", "check", "--quiet"],
                          cwd=os.path.join(ROOT, "leptos-grade"), capture_output=True, text=True)
    with open(GRADED, "w") as f:
        f.write(open(GOLDEN).read())
    if proc.returncode == 0:
        return "PASS - cargo check clean vs leptos 0.9.0-rc2"
    err = next((l for l in proc.stderr.splitlines() if l.startswith("error")), proc.stderr[:500])
    return f"FAIL\n{err}"


def log_attempt(pair_id, prompt_file, rag_choice, model, passed):
    os.makedirs(os.path.dirname(LOG), exist_ok=True)
    new = not os.path.exists(LOG)
    with open(LOG, "a", newline="") as f:
        w = csv.writer(f)
        if new:
            w.writerow(["ts", "pair_id", "prompt", "prompt_sha256", "rag", "model", "pass"])
        prompt = open(os.path.join(DATA, "prompts", prompt_file)).read()
        w.writerow([datetime.datetime.now(datetime.timezone.utc).isoformat(),
                    pair_id or "adhoc", prompt_file,
                    hashlib.sha256(prompt.encode()).hexdigest()[:12], rag_choice, model, passed])


def main():
    import gradio as gr

    with gr.Blocks(title="React -> Leptos prompt lab") as demo:
        gr.Markdown("# React → Leptos prompt lab (local Ollama + cargo gate)")
        with gr.Row():
            pair = gr.Dropdown(choices=["(adhoc)"] + list_pairs(), value="(adhoc)",
                               label="Held-out pair (optional, fills the TSX)")
            prompt_file = gr.Dropdown(choices=list_prompts(),
                                      value="translate-v6-ownership.txt"
                                      if "translate-v6-ownership.txt" in list_prompts()
                                      else list_prompts()[0],
                                      label="Prompt version")
            rag_choice = gr.Dropdown(choices=list_rag_options(), value=list_rag_options()[0],
                                     label="RAG index")
            rag_k = gr.Slider(0, 8, value=4, step=1, label="rag-k")
            model = gr.Dropdown(choices=list_models(), value=list_models()[0], label="Model")
            think = gr.Dropdown(choices=["low", "medium", "high"], value="low", label="think")
            num_ctx = gr.Slider(4096, 16384, value=8192, step=1024, label="num-ctx")

        tsx = gr.TextArea(label="React TSX", lines=14,
                          placeholder="paste App.tsx here (or pick a pair above)")
        try:
            out = gr.Code(label="Leptos output", language="rust", lines=18)
        except ValueError:
            # gradio >= 6 dropped "rust" from gr.Code's language list
            out = gr.Code(label="Leptos output", lines=18)
        gen_btn = gr.Button("Generate")
        grade_btn = gr.Button("Grade (cargo check)")
        verdict = gr.Textbox(label="Grader verdict", interactive=False)
        status = gr.Textbox(label="Status", interactive=False)

        def fill_pair(pid):
            if pid and pid != "(adhoc)":
                return open(os.path.join(DATA, "pairs", pid, "App.tsx")).read()
            return ""

        pair.change(fill_pair, inputs=pair, outputs=tsx)

        def do_generate(*a):
            text, _ = generate(*a)
            return text, "generated"

        def do_grade(rust, pid, prompt_file, rag_choice, model):
            v = grade(rust)
            log_attempt(pid if pid != "(adhoc)" else "", prompt_file, rag_choice, model,
                        "pass" if v.startswith("PASS") else "fail")
            return v

        gen_btn.click(do_generate,
                      inputs=[tsx, pair, prompt_file, rag_choice, rag_k, model, think, num_ctx],
                      outputs=[out, status])
        grade_btn.click(do_grade, inputs=[out, pair, prompt_file, rag_choice, model],
                        outputs=verdict)

    demo.launch()


if __name__ == "__main__":
    main()
