#!/usr/bin/env python3
"""Run a local Ollama baseline over the frozen held-out 20.

Examples:
  # Smoke test on C001 only (training example, not held-out)
  python3 leptos-project/run_ollama_baseline.py --smoke

  # Full local Qwen baseline
  python3 leptos-project/run_ollama_baseline.py \
    --model qwen2.5-coder:7b \
    --run-id run-002b-baseline-qwen7b-ollama-q4km

Then grade and report:
  python3 leptos-project/grade_run.py run-002b-baseline-qwen7b-ollama-q4km
  python3 leptos-project/report_run.py run-002b-baseline-qwen7b-ollama-q4km
"""

import argparse
import datetime
import glob
import hashlib
import json
import os
import sys
import time

import requests


ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")
ENDPOINT = "http://localhost:11434/api/chat"
TAGS_ENDPOINT = "http://localhost:11434/api/tags"
sys.path.insert(0, os.path.join(ROOT, "rag"))


def load_pairs(split: str):
    pairs = []
    for path in sorted(glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))):
        with open(path) as f:
            meta = json.load(f)
        if meta.get("split") == split:
            pairs.append(meta)
    return sorted(pairs, key=lambda m: m["id"])


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--model", default="qwen2.5-coder:7b")
    parser.add_argument("--run-id", default="run-002b-baseline-qwen7b-ollama-q4km")
    parser.add_argument("--smoke", action="store_true", help="Run C001 only into a smoke folder")
    parser.add_argument("--only", default="", help="Comma-separated pair IDs to run (e.g. C035); default: all held-out")
    parser.add_argument("--dry-run", action="store_true", help="List what would run; no network calls")
    parser.add_argument("--temperature", type=float, default=0.0)
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--num-ctx", type=int, default=4096)
    parser.add_argument("--num-predict", type=int, default=1024)
    parser.add_argument("--prompt", default="translate-v1.txt", help="Prompt filename under leptos-data/prompts/")
    parser.add_argument("--think", action="store_true",
                        help="Enable thinking mode (default off, for comparability with non-thinking models)")
    parser.add_argument("--think-level", choices=["low", "medium", "high"], default=None,
                        help="Reasoning level for models such as gpt-oss that ignore boolean think")
    parser.add_argument("--rag-k", type=int, default=0,
                        help="Retrieve top-k RAG chunks per component (0 disables RAG)")
    parser.add_argument("--rag-index", default=os.path.join(DATA, "rag", "index-v0.json"),
                        help="Path to RAG index JSON")
    parser.add_argument("--user-reminder", default="",
                        help="Text appended to the user message after App.tsx (e.g. hard-rule reminders for prompt v5)")
    args = parser.parse_args()
    think_value = args.think_level if args.think_level else args.think

    prompt_path = os.path.join(DATA, "prompts", args.prompt)
    prompt = open(prompt_path).read()
    prompt_hash = hashlib.sha256(prompt.encode()).hexdigest()

    if args.smoke:
        pairs = [m for m in load_pairs("train") if m["id"] == "C001"]
        run_id = f"{args.run_id}-smoke-c001"
    else:
        pairs = load_pairs("heldout")
        if args.only:
            only = {c.strip() for c in args.only.split(",") if c.strip()}
            pairs = [m for m in pairs if m["id"] in only]
        run_id = args.run_id

    print(f"run_id: {run_id}")
    print(f"model: {args.model}")
    print(f"pairs: {len(pairs)} ({', '.join(m['id'] for m in pairs)})")
    print(f"prompt: {prompt_path} sha256={prompt_hash}")
    print(f"rag_k: {args.rag_k}")
    rag_index = None
    if args.rag_k > 0:
        from retrieve import load_index
        rag_index = load_index(args.rag_index)
        print(f"rag_index: {rag_index['_path']} sha256={rag_index['_sha256']}")

    if args.dry_run:
        print("dry run only; no Ollama calls made")
        return 0

    # Check Ollama is up and the model is present before writing a manifest.
    try:
        tags = requests.get(TAGS_ENDPOINT, timeout=10)
        tags.raise_for_status()
    except Exception as exc:
        print(f"Ollama is not reachable at {TAGS_ENDPOINT}: {exc}", file=sys.stderr)
        print("Start Ollama, then pull the model: ollama pull qwen2.5-coder:7b", file=sys.stderr)
        return 1

    available = [m.get("name") for m in tags.json().get("models", [])]
    if args.model not in available:
        print(f"Model {args.model!r} not found in Ollama. Available: {available}", file=sys.stderr)
        print(f"Pull it first: ollama pull {args.model}", file=sys.stderr)
        return 1

    out_dir = os.path.join(DATA, "results", run_id)
    os.makedirs(out_dir, exist_ok=True)
    manifest_path = os.path.join(DATA, "runs", f"{run_id}.json")
    manifest = {
        "run_id": run_id,
        "status": "running",
        "model": args.model,
        "provider": "ollama-local",
        "endpoint": ENDPOINT,
        "prompt_file": f"leptos-data/prompts/{args.prompt}",
        "prompt_sha256": prompt_hash,
        "temperature": args.temperature,
        "seed": args.seed,
        "num_ctx": args.num_ctx,
        "num_predict": args.num_predict,
        "think": think_value,
        "user_reminder": args.user_reminder or None,
        "rag": {
            "enabled": args.rag_k > 0,
            "k": args.rag_k,
            "index_path": rag_index["_path"] if rag_index else None,
            "index_sha256": rag_index["_sha256"] if rag_index else None,
            "index_version": rag_index.get("index_version") if rag_index else None,
        },
        "split": "train-smoke" if args.smoke else "heldout",
        "pair_ids": [m["id"] for m in pairs],
        "grader": "leptos-grade cargo check, leptos 0.9.0-rc2",
        "golden_set_version": open(os.path.join(DATA, "golden_version.txt")).read().strip(),
        "started_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "notes": "Local Ollama Q4_K_M baseline. Separate run ID from Colab/Unsloth 4-bit run-002 because quantization/runtime differ.",
    }
    with open(manifest_path, "w") as f:
        json.dump(manifest, f, indent=2)
    print("manifest:", manifest_path)

    metadata_path = os.path.join(out_dir, "generation_metadata.json")
    generation_metadata = {}
    if os.path.exists(metadata_path):
        generation_metadata = json.load(open(metadata_path))

    for meta in pairs:
        cid = meta["id"]
        out_path = os.path.join(out_dir, f"{cid}.rs")
        if os.path.exists(out_path):
            print(cid, "skip (output exists)")
            continue

        react = open(os.path.join(DATA, "pairs", cid, "App.tsx")).read()
        system_prompt = prompt
        retrieved = []
        if rag_index is not None:
            from retrieve import retrieve_context
            context, chunks = retrieve_context(
                rag_index, react, k=args.rag_k, exclude_pair_id=cid
            )
            system_prompt = f"{prompt}\n\n{context}"
            retrieved = [
                {"id": c["id"], "score": c["score"], "source": c["source"],
                 "kind": c.get("kind"), "pair_id": c.get("pair_id")}
                for c in chunks
            ]
        started = time.time()
        resp = requests.post(
            ENDPOINT,
            json={
                "model": args.model,
                "messages": [
                    {"role": "system", "content": system_prompt},
                    {"role": "user", "content": react + ("\n\n" + args.user_reminder if args.user_reminder else "")},
                ],
                "stream": False,
                "think": bool(think_value),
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
        thinking = payload["message"].get("thinking") or ""
        latency = time.time() - started

        generation_metadata[cid] = {
            "latency_seconds": round(latency, 3),
            "input_tokens": payload.get("prompt_eval_count"),
            "output_tokens": payload.get("eval_count"),
            "output_chars": len(answer),
            "thinking_chars": len(thinking),
            "done_reason": payload.get("done_reason"),
            "total_duration_ns": payload.get("total_duration"),
            "load_duration_ns": payload.get("load_duration"),
            "prompt_eval_duration_ns": payload.get("prompt_eval_duration"),
            "eval_duration_ns": payload.get("eval_duration"),
            "rag_retrieved": retrieved,
        }
        with open(metadata_path, "w") as f:
            json.dump(generation_metadata, f, indent=2)

        if not answer.strip():
            print(
                f"{cid} EMPTY OUTPUT: thinking_chars={len(thinking)} "
                f"output_tokens={payload.get('eval_count')} done_reason={payload.get('done_reason')}",
                file=sys.stderr,
            )
            print("Stopping: empty output usually means thinking consumed the token budget or think=false was ignored.", file=sys.stderr)
            manifest["status"] = "failed-empty-output"
            manifest["failed_component"] = cid
            with open(manifest_path, "w") as f:
                json.dump(manifest, f, indent=2)
            return 2

        with open(out_path, "w") as f:
            f.write(answer)

        print(cid, meta.get("tier"), meta.get("title"), "done", len(answer), "chars", round(latency, 1), "s")

    manifest["status"] = "generated"
    manifest["finished_at"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    with open(manifest_path, "w") as f:
        json.dump(manifest, f, indent=2)

    print(f"{len(pairs)} outputs in {out_dir}")
    print(f"next: python3 leptos-project/grade_run.py {run_id}")
    print(f"then: python3 leptos-project/report_run.py {run_id}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
