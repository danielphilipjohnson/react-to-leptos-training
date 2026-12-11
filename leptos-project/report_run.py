#!/usr/bin/env python3
"""Build a per-component pass/fail report for one graded run.

Reads:
  leptos-data/scoreboard.csv
  leptos-data/pairs/<ID>/pair.json
  leptos-data/results/<run_id>/summary.json            (optional, for errors)
  leptos-data/results/<run_id>/generation_metadata.json (optional, for latency/tokens)

Writes into leptos-data/results/<run_id>/:
  component_report.csv
  component_report.json
  component_report.md

Usage:
  python3 leptos-project/report_run.py run-002-baseline-qwen7b-untuned
"""

import csv
import json
import os
import sys
from collections import Counter, defaultdict

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")


def load_json(path, default):
    if not os.path.exists(path):
        return default
    with open(path) as f:
        return json.load(f)


def classify_error(error: str, output_text: str) -> str:
    text = f"{error}\n{output_text[:500]}".lower()
    if "```" in output_text or output_text.lstrip().lower().startswith(("here", "the ", "this ")):
        return "format/prose/markdown"
    rules = [
        ("async/resource", ["resource", "async", "future", "spawn_local"]),
        ("context", ["context", "provide_context", "use_context"]),
        ("effect/timer/lifecycle", ["effect", "interval", "timer", "on_cleanup"]),
        ("ownership/clone/closure", ["borrow", "clone", "closure", "moved", "ownership", "lifetime"]),
        ("signal read/write", ["signal", "readsignal", "writesignal", "rw_signal", "get_untracked"]),
        ("view! syntax", ["view!", "expected", "mismatched", "unclosed", "unexpected token"]),
        ("props/children/callbacks", ["prop", "children", "callback"]),
        ("conditional/list rendering", ["show", "for", "each", "key", "fallback"]),
        ("event/input binding", ["on:", "prop:value", "bind:", "event"]),
        ("hallucinated Leptos API", ["cannot find", "no function", "no method", "unresolved import", "not found in"]),
        ("missing import/type inference", ["type annotations", "cannot infer", "import"]),
    ]
    for label, needles in rules:
        if any(n in text for n in needles):
            return label
    return "other/uncategorised" if error else ""


def main() -> int:
    run_id = sys.argv[1] if len(sys.argv) > 1 else "run-002-baseline-qwen7b-untuned"
    results_dir = os.path.join(DATA, "results", run_id)
    scoreboard = os.path.join(DATA, "scoreboard.csv")

    if not os.path.isdir(results_dir):
        print(f"No results directory: {results_dir}", file=sys.stderr)
        return 1
    if not os.path.exists(scoreboard):
        print(f"No scoreboard: {scoreboard}", file=sys.stderr)
        return 1

    summary = load_json(os.path.join(results_dir, "summary.json"), {})
    generation = load_json(os.path.join(results_dir, "generation_metadata.json"), {})
    if isinstance(generation, list):
        generation = {row.get("pair_id"): row for row in generation}
    errors = {row.get("pair_id"): row.get("error", "") for row in summary.get("failures", [])}

    rows = []
    with open(scoreboard, newline="") as f:
        for row in csv.DictReader(f):
            if row.get("run_id") != run_id:
                continue
            cid = row["pair_id"]
            meta = load_json(os.path.join(DATA, "pairs", cid, "pair.json"), {})
            output_path = os.path.join(results_dir, f"{cid}.rs")
            output_text = open(output_path).read() if os.path.exists(output_path) else ""
            gen = generation.get(cid, {}) if isinstance(generation, dict) else {}
            error = errors.get(cid, "")
            status = row.get("compile_status", "")
            rows.append({
                "pair_id": cid,
                "title": meta.get("title", ""),
                "tier": meta.get("tier", ""),
                "tags": ";".join(meta.get("tags", [])),
                "compile_status": status,
                "behaviour_status": row.get("behaviour_status", ""),
                "failure_category": "" if status == "pass" else classify_error(error, output_text),
                "first_error": error,
                "latency_seconds": gen.get("latency_seconds", ""),
                "input_tokens": gen.get("input_tokens", ""),
                "output_tokens": gen.get("output_tokens", ""),
                "output_chars": len(output_text),
                "output_file": f"{cid}.rs" if output_text else "",
            })

    rows.sort(key=lambda r: r["pair_id"])
    if not rows:
        print(f"No scoreboard rows found for {run_id}. Grade the run first.", file=sys.stderr)
        return 1

    passes = [r for r in rows if r["compile_status"] == "pass"]
    failures = [r for r in rows if r["compile_status"] != "pass"]
    per_tier = defaultdict(lambda: [0, 0])
    for r in rows:
        per_tier[r["tier"]][1] += 1
        if r["compile_status"] == "pass":
            per_tier[r["tier"]][0] += 1

    report = {
        "run_id": run_id,
        "overall": f"{len(passes)}/{len(rows)}",
        "compile_pct": round(100.0 * len(passes) / len(rows), 1),
        "per_tier": {
            tier: {"pass": ok, "total": total, "pct": round(100.0 * ok / total, 1)}
            for tier, (ok, total) in sorted(per_tier.items())
        },
        "passed_components": [r["pair_id"] for r in passes],
        "failed_components": [r["pair_id"] for r in failures],
        "failure_categories": dict(Counter(r["failure_category"] for r in failures)),
        "components": rows,
    }

    csv_path = os.path.join(results_dir, "component_report.csv")
    with open(csv_path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)

    json_path = os.path.join(results_dir, "component_report.json")
    with open(json_path, "w") as f:
        json.dump(report, f, indent=2)

    md_path = os.path.join(results_dir, "component_report.md")
    with open(md_path, "w") as f:
        f.write(f"# {run_id} — component report\n\n")
        f.write(f"**Compile@1:** {len(passes)}/{len(rows)} ({report['compile_pct']}%)\n\n")
        f.write("## Per tier\n\n| Tier | Pass | Total | % |\n| --- | ---: | ---: | ---: |\n")
        for tier, vals in report["per_tier"].items():
            f.write(f"| {tier} | {vals['pass']} | {vals['total']} | {vals['pct']} |\n")
        f.write("\n## Passed components\n\n")
        if passes:
            for r in passes:
                f.write(f"- {r['pair_id']} {r['title']} ({r['tier']}; {r['tags']})\n")
        else:
            f.write("- None\n")
        f.write("\n## Failed components\n\n")
        if failures:
            f.write("| ID | Component | Tier | Tags | Category | First error |\n")
            f.write("| --- | --- | --- | --- | --- | --- |\n")
            for r in failures:
                err = (r["first_error"] or "").replace("|", "\\|")
                f.write(f"| {r['pair_id']} | {r['title']} | {r['tier']} | {r['tags']} | {r['failure_category']} | {err} |\n")
        else:
            f.write("- None\n")
        f.write("\n## Failure categories\n\n")
        if report["failure_categories"]:
            for category, count in Counter(report["failure_categories"]).most_common():
                f.write(f"- {category}: {count}\n")
        else:
            f.write("- None\n")

    print(f"{run_id}: {len(passes)}/{len(rows)} passed ({report['compile_pct']}%)")
    print("passed:", ", ".join(report["passed_components"]) or "none")
    print("failed:", ", ".join(report["failed_components"]) or "none")
    print(f"wrote {csv_path}")
    print(f"wrote {json_path}")
    print(f"wrote {md_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
