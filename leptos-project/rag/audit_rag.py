#!/usr/bin/env python3
"""RAG audit: per held-out pair, join retrieved IDs with pass/fail across runs.

Work items 1 and 5 of issue #21. For a target run, reports:
  - compile@1 for the target and each baseline run
  - per-pair table: retrieved chunk IDs, baseline vs target status, error category
  - gained/lost pair IDs vs each baseline
  - failure-category counts and a retrieved-ID frequency summary

Writes leptos-data/results/<run_id>/rag_audit.md and prints the summary.

Usage:
  python3 rag/audit_rag.py --run run-501-gptoss20b-prompt-v4-rag-v0-think-low \
      --baselines run-225-gptoss20b-prompt-v4-think-low
  # after the v1 rerun:
  python3 rag/audit_rag.py --run run-502-...-rag-v1-... \
      --baselines run-225-gptoss20b-prompt-v4-think-low,run-501-gptoss20b-prompt-v4-rag-v0-think-low
"""
import argparse
import csv
import json
import os
from collections import Counter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, "leptos-data")

ERROR_RULES = [
    ("external-crate (gloo/wasm_bindgen)", ["e0433", "e0432", "gloo", "wasm_bindgen", "unresolved import"]),
    ("closure FnOnce (E0525)", ["e0525", "fnonce"]),
    ("moved value (E0382)", ["e0382", "moved"]),
    ("if/else type mismatch (E0308)", ["e0308"]),
    ("variable shadowing / mismatched types", ["e0599", "e0061", "expected identifier"]),
    ("type annotations needed (E0282)", ["e0282", "type annotations"]),
    ("trait bound (E0277)", ["e0277", "can't compare", "not satisfied"]),
    ("method not found (E0599 dup)", ["e0599"]),
    ("syntax", ["expected", "unexpected", "unclosed"]),
]


def classify(error):
    e = (error or "").lower()
    for label, needles in ERROR_RULES:
        if any(n in e for n in needles):
            return label
    return "other"


def load_scoreboard():
    board = {}
    with open(os.path.join(DATA, "scoreboard.csv"), newline="") as f:
        for row in csv.DictReader(f):
            board[(row["pair_id"], row["run_id"])] = row.get("compile_status", "")
    return board


def load_json(path, default):
    if not os.path.exists(path):
        return default
    with open(path) as f:
        return json.load(f)


def run_facts(run_id):
    res = os.path.join(DATA, "results", run_id)
    summary = load_json(os.path.join(res, "summary.json"), {})
    gen = load_json(os.path.join(res, "generation_metadata.json"), {})
    if isinstance(gen, list):
        gen = {r.get("pair_id"): r for r in gen}
    errors = {r.get("pair_id"): r.get("error", "") for r in summary.get("failures", [])}
    return summary, gen, errors


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", required=True, help="target run id (RAG run to audit)")
    ap.add_argument("--baselines", default="run-225-gptoss20b-prompt-v4-think-low",
                    help="comma-separated baseline run ids")
    args = ap.parse_args()
    baselines = [b.strip() for b in args.baselines.split(",") if b.strip()]

    board = load_scoreboard()
    heldout = sorted({pid for (pid, rid) in board if rid == args.run})
    run_summary, gen, errors = run_facts(args.run)
    base_facts = {b: run_facts(b) for b in baselines}

    def status(rid, cid):
        return board.get((cid, rid), "?")

    def retrieved(cid):
        items = gen.get(cid, {}).get("rag_retrieved", [])
        return [f"{i.get('pair_id') or (i.get('id') or '')[:24]}({i.get('source')})" for i in items]

    lines = []
    lines.append(f"# RAG audit: {args.run}\n")
    lines.append(f"- target run: `{args.run}`  overall: **{run_summary.get('overall', '?')}** (compile@1)")
    for b in baselines:
        bs = base_facts[b][0]
        lines.append(f"- baseline `{b}`  overall: **{bs.get('overall', '?')}**")
    lines.append("")
    lines.append("## Per held-out pair\n")
    lines.append("| Pair | Tier | " + " | ".join(b.split("-")[1] for b in baselines) + f" | {args.run.split('-')[1]} | Error category | Retrieved IDs |")
    lines.append("| --- | --- | " + " | ".join(["---"] * len(baselines)) + " | --- | --- | --- |")
    cat_counts = Counter()
    retrieved_counter = Counter()
    for cid in heldout:
        meta = load_json(os.path.join(DATA, "pairs", cid, "pair.json"), {})
        st = status(args.run, cid)
        cat = "" if st == "pass" else classify(errors.get(cid, ""))
        if st != "pass":
            cat_counts[cat] += 1
        ret = retrieved(cid)
        for r in ret:
            retrieved_counter[r] += 1
        base_cells = " | ".join(status(b, cid) for b in baselines)
        lines.append(f"| {cid} | {meta.get('tier','')} | {base_cells} | {st} | {cat} | {', '.join(ret)} |")
    lines.append("")
    lines.append("## Gained / lost vs baselines\n")
    for b in baselines:
        gained = [c for c in heldout if status(args.run, c) == "pass" and status(b, c) != "pass"]
        lost = [c for c in heldout if status(args.run, c) != "pass" and status(b, c) == "pass"]
        lines.append(f"- vs `{b}`: gained {gained or '[]'}; lost {lost or '[]'}")
    lines.append("")
    lines.append("## Failure categories (target run)\n")
    for cat, n in cat_counts.most_common():
        lines.append(f"- {cat}: {n}")
    if not cat_counts:
        lines.append("- none")
    lines.append("")
    lines.append("## Retrieved ID frequency (target run)\n")
    for rid, n in retrieved_counter.most_common(15):
        lines.append(f"- {rid}: {n}")
    lines.append("")

    report = "\n".join(lines)
    out_dir = os.path.join(DATA, "results", args.run)
    os.makedirs(out_dir, exist_ok=True)
    out_path = os.path.join(out_dir, "rag_audit.md")
    with open(out_path, "w") as f:
        f.write(report)
    print(report)
    print(f"wrote {out_path}")


if __name__ == "__main__":
    main()
