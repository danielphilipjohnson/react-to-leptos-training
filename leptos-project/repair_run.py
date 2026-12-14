#!/usr/bin/env python3
"""Compiler-error repair pass for a graded run.

For each pair that failed `cargo check` in a source run, re-prompt the model
with the original App.tsx, its previous output, and the full cargo error, and
ask for a fixed file. Outputs land in results/<run_id>/ as a new run that can
be graded like any other.

Examples:
  python3 leptos-project/repair_run.py run-502-gptoss20b-prompt-v4-rag-v1-think-low \
    --run-id run-602-gptoss20b-prompt-v5-rag-v1-repair --prompt translate-v5-hard-rules.txt \
    --model gpt-oss:20b --think-level low --rag-k 4 \
    --rag-index leptos-project/leptos-data/rag/index-v1.json
  python3 leptos-project/grade_run.py run-602-gptoss20b-prompt-v5-rag-v1-repair
  python3 leptos-project/rag/audit_rag.py --run run-602-... \
    --baselines run-225-...,run-501-...,run-502-...
"""

import argparse
import datetime
import hashlib
import json
import os
import subprocess
import sys
import time

import requests

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")
ENDPOINT = "http://localhost:11434/api/chat"
TAGS_ENDPOINT = "http://localhost:11434/api/tags"
GRADED = os.path.join(ROOT, "leptos-grade", "src", "graded.rs")
GOLDEN = os.path.join(DATA, "pairs", "C001", "lib.rs")
sys.path.insert(0, os.path.join(ROOT, "rag"))

MAX_ERROR_CHARS = 2000


def cargo_error_for(output_text):
    """Full cargo check stderr for an output, restoring graded.rs afterwards."""
    with open(GRADED, "w") as f:
        f.write(output_text)
    proc = subprocess.run(
        ["cargo", "check", "--quiet"],
        cwd=os.path.join(ROOT, "leptos-grade"),
        capture_output=True, text=True,
    )
    with open(GRADED, "w") as f:
        f.write(open(GOLDEN).read())
    if proc.returncode == 0:
        return ""
    err = proc.stderr.strip()
    return err[:MAX_ERROR_CHARS]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("source_run_id")
    ap.add_argument("--run-id", default=None)
    ap.add_argument("--model", default="gpt-oss:20b")
    ap.add_argument("--prompt", default="translate-v5-hard-rules.txt")
    ap.add_argument("--think-level", choices=["low", "medium", "high"], default="low")
    ap.add_argument("--temperature", type=float, default=0.0)
    ap.add_argument("--seed", type=int, default=42)
    ap.add_argument("--num-ctx", type=int, default=8192)
    ap.add_argument("--num-predict", type=int, default=3000)
    ap.add_argument("--rag-k", type=int, default=0)
    ap.add_argument("--rag-index", default=os.path.join(DATA, "rag", "index-v1.json"))
    ap.add_argument("--user-reminder", default="")
    ap.add_argument("--only", default="", help="comma-separated pair IDs to repair (default: all failed)")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    source_dir = os.path.join(DATA, "results", args.source_run_id)
    if not os.path.isdir(source_dir):
        print(f"source run not found: {source_dir}", file=sys.stderr)
        return 1
    run_id = args.run_id or f"{args.source_run_id}-repair"

    summary_path = os.path.join(source_dir, "summary.json")
    summary = json.load(open(summary_path)) if os.path.exists(summary_path) else {}
    failed = {f["pair_id"] for f in summary.get("failures", [])}
    outputs = sorted(f for f in os.listdir(source_dir) if f.endswith(".rs"))
    targets = [f[:-3] for f in outputs if (not failed or f[:-3] in failed)]
    if args.only:
        only = {c.strip() for c in args.only.split(",") if c.strip()}
        targets = [c for c in targets if c in only]
    if not targets:
        print("nothing to repair (no failed outputs found)")
        return 0

    prompt = open(os.path.join(DATA, "prompts", args.prompt)).read()
    prompt_hash = hashlib.sha256(prompt.encode()).hexdigest()

    rag_index = None
    if args.rag_k > 0:
        from retrieve import load_index
        rag_index = load_index(args.rag_index)

    print(f"run_id: {run_id}")
    print(f"source: {args.source_run_id}  repairing: {', '.join(targets)}")
    print(f"model: {args.model}  prompt: {args.prompt} sha256={prompt_hash}  rag_k: {args.rag_k}")
    if args.dry_run:
        print("dry run only; no Ollama calls made")
        return 0

    try:
        tags = requests.get(TAGS_ENDPOINT, timeout=10)
        tags.raise_for_status()
    except Exception as exc:
        print(f"Ollama is not reachable at {TAGS_ENDPOINT}: {exc}", file=sys.stderr)
        return 1
    available = [m.get("name") for m in tags.json().get("models", [])]
    if args.model not in available:
        print(f"Model {args.model!r} not found. Available: {available}", file=sys.stderr)
        return 1

    out_dir = os.path.join(DATA, "results", run_id)
    os.makedirs(out_dir, exist_ok=True)
    manifest = {
        "run_id": run_id,
        "status": "running",
        "kind": "repair",
        "source_run_id": args.source_run_id,
        "model": args.model,
        "provider": "ollama-local",
        "prompt_file": f"leptos-data/prompts/{args.prompt}",
        "prompt_sha256": prompt_hash,
        "temperature": args.temperature,
        "seed": args.seed,
        "num_ctx": args.num_ctx,
        "num_predict": args.num_predict,
        "think": args.think_level,
        "user_reminder": args.user_reminder or None,
        "rag": {
            "enabled": args.rag_k > 0,
            "k": args.rag_k,
            "index_version": rag_index.get("index_version") if rag_index else None,
        },
        "pair_ids": targets,
        "grader": "leptos-grade cargo check, leptos 0.9.0-rc2",
        "golden_set_version": open(os.path.join(DATA, "golden_version.txt")).read().strip(),
        "started_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    }
    manifest_path = os.path.join(DATA, "runs", f"{run_id}.json")
    with open(manifest_path, "w") as f:
        json.dump(manifest, f, indent=2)

    metadata = {}
    metadata_path = os.path.join(out_dir, "generation_metadata.json")

    for cid in targets:
        out_path = os.path.join(out_dir, f"{cid}.rs")
        if os.path.exists(out_path):
            print(cid, "skip (output exists)")
            continue
        react = open(os.path.join(DATA, "pairs", cid, "App.tsx")).read()
        prev = open(os.path.join(source_dir, f"{cid}.rs")).read()
        error = cargo_error_for(prev)
        system_prompt = prompt
        if rag_index is not None:
            from retrieve import retrieve_context
            context, _ = retrieve_context(rag_index, react, k=args.rag_k, exclude_pair_id=cid)
            system_prompt = f"{prompt}\n\n{context}"
        user = (
            f"{react}\n\n"
            f"Your previous Leptos translation failed `cargo check` (leptos 0.9.0-rc2) with:\n"
            f"{error}\n\nPrevious output:\n{prev}\n\n"
            f"Fix the Rust so it passes `cargo check`. Return only raw Rust code - no markdown, "
            f"no code fences, no explanations."
        )
        if args.user_reminder:
            user += f"\n\n{args.user_reminder}"
        started = time.time()
        resp = requests.post(
            ENDPOINT,
            json={
                "model": args.model,
                "messages": [
                    {"role": "system", "content": system_prompt},
                    {"role": "user", "content": user},
                ],
                "stream": False,
                "think": args.think_level,
                "options": {
                    "temperature": args.temperature,
                    "seed": args.seed,
                    "num_ctx": args.num_ctx,
                    "num_predict": args.num_predict,
                },
            },
            timeout=600,
        )
        resp.raise_for_status()
        payload = resp.json()
        answer = payload["message"].get("content") or ""
        latency = time.time() - started
        metadata[cid] = {
            "latency_seconds": round(latency, 3),
            "output_tokens": payload.get("eval_count"),
            "done_reason": payload.get("done_reason"),
            "repair_of": args.source_run_id,
        }
        with open(metadata_path, "w") as f:
            json.dump(metadata, f, indent=2)
        if not answer.strip():
            print(f"{cid} EMPTY OUTPUT", file=sys.stderr)
            continue
        with open(out_path, "w") as f:
            f.write(answer)
        print(cid, "repaired", len(answer), "chars", round(latency, 1), "s")

    manifest["status"] = "generated"
    manifest["finished_at"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    with open(manifest_path, "w") as f:
        json.dump(manifest, f, indent=2)
    print(f"{len(targets)} repairs in {out_dir}")
    print(f"next: python3 leptos-project/grade_run.py {run_id}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
