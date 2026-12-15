#!/usr/bin/env python3
"""Attribute compile@1 scores to prompt / RAG / repair tracks.

Reads a leptos-data directory (scoreboard.csv, runs/*.json, results/*/summary.json)
and writes:

  <data>/run_tracks.csv      label layer: one row per run with track + denominator.
                             scoreboard.csv itself is append-only and is never modified.
  <out>/ATTRIBUTION.md       per-run table, prompt ladder, RAG ladder, repair section,
                             per-tier breakdown and failure categories.
  <out>/charts/*.svg        charts (requires matplotlib; skipped with a warning if absent).

Usage:
  python report_attribution.py --data leptos-project/leptos-data --out leptos-project/docs
"""

import argparse
import csv
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

PASS_VALUES = {"pass", "passed", "ok", "true", "1", "success"}
ERROR_CODE_RE = re.compile(r"E\d{4}")

ERROR_CATEGORIES = {
    "E0308": "type mismatch",
    "E0382": "use of moved value",
    "E0425": "unresolved name / spawn_local",
    "E0432": "unresolved import",
    "E0525": "borrow / closure mismatch",
    "E0593": "closure signature mismatch",
    "E0599": "method not found",
    "E0277": "trait bound not satisfied",
    "E0282": "type annotation needed",
}


def load_scoreboard(path: Path):
    """Return {run_id: [(pair_id, status, blob)]} from scoreboard.csv."""
    rows = defaultdict(list)
    with path.open(newline="", encoding="utf-8") as fh:
        reader = csv.reader(fh)
        header = next(reader, None)
        header = [h.strip().lower() if h else "" for h in header] if header else []
        idx = {"run_id": 0, "pair_id": 1, "status": 2}
        if header:
            for i, h in enumerate(header):
                if h in ("run_id", "run", "id") and "run_id" not in idx.values():
                    pass
            if "run_id" in header:
                idx["run_id"] = header.index("run_id")
            if "pair_id" in header:
                idx["pair_id"] = header.index("pair_id")
            if "status" in header:
                idx["status"] = header.index("status")
        for row in reader:
            if not row or not row[idx["run_id"]].strip():
                continue
            run_id = row[idx["run_id"]].strip()
            pair_id = row[idx["pair_id"]].strip() if len(row) > idx["pair_id"] else ""
            status = row[idx["status"]].strip().lower() if len(row) > idx["status"] else ""
            blob = " | ".join(row)
            rows[run_id].append((pair_id, status, blob))
    return rows


def load_manifests(runs_dir: Path):
    manifests = {}
    for p in sorted(runs_dir.glob("*.json")):
        try:
            data = json.loads(p.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            continue
        run_id = data.get("run_id") or p.stem
        data.setdefault("run_id", run_id)
        manifests[run_id] = data
    return manifests


def track_of(manifest):
    if str(manifest.get("kind", "")).lower() == "repair":
        return "repair"
    rag = manifest.get("rag") or {}
    if rag.get("enabled"):
        return "rag"
    return "prompt"


def rag_label(manifest):
    rag = manifest.get("rag") or {}
    if not rag.get("enabled"):
        return "-"
    return f"rag{rag.get('index_version') or '?'} k={rag.get('k', '?')}"


def prompt_label(manifest):
    pf = str(manifest.get("prompt_file") or "")
    m = re.search(r"translate-(v\d+)", pf)
    return m.group(1) if m else pf or "-"


def build_run_rows(scoreboard, manifests):
    rows = []
    for run_id, entries in scoreboard.items():
        manifest = manifests.get(run_id, {})
        denominator = len(entries)
        passes = [e for e in entries if e[1] in PASS_VALUES]
        fail_blob = " ".join(e[2] for e in entries if e[1] not in PASS_VALUES)
        codes = ERROR_CODE_RE.findall(fail_blob)
        rows.append({
            "run_id": run_id,
            "track": track_of(manifest),
            "model": manifest.get("model", "?"),
            "prompt": prompt_label(manifest),
            "rag": rag_label(manifest),
            "kind": manifest.get("kind", "raw"),
            "source_run_id": manifest.get("source_run_id") or "",
            "denominator": denominator,
            "pass": len(passes),
            "score": (len(passes) / denominator) if denominator else 0.0,
            "pass_pairs": sorted({e[0] for e in passes}),
            "fail_pairs": sorted({e[0] for e in entries if e[1] not in PASS_VALUES}),
            "error_codes": codes,
        })
    rows.sort(key=lambda r: r["run_id"])
    return rows


def write_run_tracks(rows, out_path: Path):
    out_path.parent.mkdir(parents=True, exist_ok=True)
    with out_path.open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["run_id", "track", "model", "prompt", "rag", "denominator", "pass", "score", "source_run_id"])
        for r in rows:
            w.writerow([r["run_id"], r["track"], r["model"], r["prompt"], r["rag"],
                        r["denominator"], r["pass"], f"{r['score']:.3f}", r["source_run_id"]])


def markdown_report(rows, tiers):
    lines = []
    lines.append("# Attribution report")
    lines.append("")
    lines.append("Generated by `leptos-project/report_attribution.py`. Regenerate with:")
    lines.append("")
    lines.append("```bash")
    lines.append("python leptos-project/report_attribution.py --data leptos-project/leptos-data --out leptos-project/docs")
    lines.append("```")
    lines.append("")
    lines.append("`scoreboard.csv` is append-only and is never edited. The track labels and per-run")
    lines.append("denominators live in `leptos-data/run_tracks.csv` (one row per run). A repair run only")
    lines.append("contains the pairs it repaired, so its denominator is its own row count, not 20.")
    lines.append("")
    lines.append("## Per-run scoreboard (labelled)")
    lines.append("")
    lines.append("| run_id | track | model | prompt | rag | pass/denom | score |")
    lines.append("|---|---|---|---|---|---|---|")
    for r in rows:
        lines.append(f"| {r['run_id']} | {r['track']} | {r['model']} | {r['prompt']} | {r['rag']} "
                     f"| {r['pass']}/{r['denominator']} | {r['score']*100:.0f}% |")
    lines.append("")

    gpt = [r for r in rows if r["model"].startswith("gpt-oss")]
    prompt_ladder = [r for r in gpt if r["track"] == "prompt"]
    rag_ladder = [r for r in gpt if r["track"] == "rag"]
    repair_runs = [r for r in rows if r["track"] == "repair"]

    if prompt_ladder:
        lines.append("## Prompt ladder (gpt-oss:20b, held-out 20)")
        lines.append("")
        lines.append("| prompt | run | pass/20 |")
        lines.append("|---|---|---|")
        for r in sorted(prompt_ladder, key=lambda r: r["prompt"]):
            lines.append(f"| {r['prompt']} | {r['run_id']} | {r['pass']}/20 |")
        lines.append("")
    if rag_ladder:
        lines.append("## RAG ladder (gpt-oss:20b, held-out 20)")
        lines.append("")
        lines.append("| run | prompt | rag | pass/20 | gained vs previous | lost vs previous |")
        lines.append("|---|---|---|---|---|---|")
        prev = None
        for r in sorted(rag_ladder, key=lambda r: (r["prompt"], r["rag"])):
            gained, lost = "", ""
            if prev is not None:
                gained = ",".join(sorted(set(r["pass_pairs"]) - set(prev["pass_pairs"]))) or "-"
                lost = ",".join(sorted(set(prev["pass_pairs"]) - set(r["pass_pairs"]))) or "-"
            lines.append(f"| {r['run_id']} | {r['prompt']} | {r['rag']} | {r['pass']}/20 | {gained} | {lost} |")
            prev = r
        lines.append("")
    if repair_runs:
        lines.append("## Repair loop")
        lines.append("")
        for r in repair_runs:
            src = r["source_run_id"] or "?"
            lines.append(f"- {r['run_id']}: {r['pass']}/{r['denominator']} repaired "
                         f"(denominator is {r['denominator']}, not 20; source run: {src}).")
            lines.append(f"  Fixed pairs: {', '.join(r['pass_pairs']) or 'none'}.")
        lines.append("")

    best = max((r for r in rows if r["denominator"] >= 20), key=lambda r: (r["score"], len(r["error_codes"])), default=None)
    if best and tiers:
        lines.append(f"## Per-tier breakdown, best run ({best['run_id']}, {best['pass']}/{best['denominator']})")
        lines.append("")
        lines.append("| tier | pairs | passed | score |")
        lines.append("|---|---|---|---|")
        for tier, pairs in tiers.items():
            passed = [p for p in pairs if p in best["pass_pairs"]]
            lines.append(f"| {tier} | {len(pairs)} | {len(passed)} | {len(passed)}/{len(pairs)} |")
        lines.append("")
        lines.append("## Failure categories, best run")
        lines.append("")
        counts = defaultdict(int)
        for code in best["error_codes"]:
            counts[f"{code} {ERROR_CATEGORIES.get(code, 'other')}"] += 1
        if counts:
            lines.append("| error | count |")
            lines.append("|---|---|")
            for k, v in sorted(counts.items(), key=lambda kv: -kv[1]):
                lines.append(f"| {k} | {v} |")
        else:
            lines.append("(no error codes recorded in scoreboard rows)")
        lines.append("")
    return "\n".join(lines)


def load_tiers(data_dir: Path):
    for cand in (data_dir / "tiers.json", data_dir / "held_out_tiers.json"):
        if cand.exists():
            try:
                return json.loads(cand.read_text(encoding="utf-8"))
            except json.JSONDecodeError:
                return {}
    return {}


def make_charts(rows, tiers, charts_dir: Path):
    try:
        import matplotlib
        matplotlib.use("Agg")
        matplotlib.rcParams["svg.fonttype"] = "none"
        import matplotlib.pyplot as plt
    except ImportError:
        print("matplotlib not available; skipping charts", file=sys.stderr)
        return
    charts_dir.mkdir(parents=True, exist_ok=True)
    track_color = {"prompt": "#4C78A8", "rag": "#54A24B", "repair": "#E45756"}

    # 1. Score by run, coloured by track.
    fig, ax = plt.subplots(figsize=(11, 5))
    labels = [f"{r['run_id'].split('-')[1]}\n{r['prompt']} {r['rag']}" for r in rows]
    scores = [r["score"] * 100 for r in rows]
    colors = [track_color.get(r["track"], "#999999") for r in rows]
    ax.bar(range(len(rows)), scores, color=colors)
    for i, r in enumerate(rows):
        ax.text(i, scores[i] + 1, f"{r['pass']}/{r['denominator']}", ha="center", fontsize=8)
    ax.set_xticks(range(len(rows)))
    ax.set_xticklabels(labels, rotation=45, ha="right", fontsize=7)
    ax.set_ylabel("compile@1 (%)")
    ax.set_title("Score by run, coloured by track (blue=prompt, green=RAG, red=repair)")
    ax.set_ylim(0, 105)
    fig.tight_layout()
    fig.savefig(charts_dir / "score_by_run.svg")
    fig.savefig(charts_dir / "score_by_run.png", dpi=150)
    plt.close(fig)

    gpt = [r for r in rows if r["model"].startswith("gpt-oss")]
    # 2. Prompt ladder.
    ladder = sorted([r for r in gpt if r["track"] == "prompt"], key=lambda r: r["prompt"])
    if ladder:
        fig, ax = plt.subplots(figsize=(7, 4))
        ax.plot([r["prompt"] for r in ladder], [r["pass"] for r in ladder], marker="o")
        for r in ladder:
            ax.annotate(f"{r['pass']}/20", (r["prompt"], r["pass"]), textcoords="offset points", xytext=(0, 8), ha="center")
        ax.set_ylabel("compile@1 passes (of 20)")
        ax.set_title("gpt-oss:20b prompt ladder")
        ax.set_ylim(0, 20)
        fig.tight_layout()
        fig.savefig(charts_dir / "prompt_ladder_gptoss.svg")
        fig.savefig(charts_dir / "prompt_ladder_gptoss.png", dpi=150)
        plt.close(fig)

    # 3. RAG ladder.
    ragl = sorted([r for r in gpt if r["track"] == "rag"], key=lambda r: (r["prompt"], r["rag"]))
    if ragl:
        fig, ax = plt.subplots(figsize=(8, 4))
        xs = [f"{r['prompt']}\n{r['rag']}" for r in ragl]
        ax.bar(xs, [r["pass"] for r in ragl], color="#54A24B")
        for i, r in enumerate(ragl):
            ax.text(i, r["pass"] + 0.2, f"{r['pass']}/20", ha="center", fontsize=9)
        ax.set_ylabel("compile@1 passes (of 20)")
        ax.set_title("gpt-oss:20b RAG ladder")
        ax.set_ylim(0, 20)
        fig.tight_layout()
        fig.savefig(charts_dir / "rag_ladder_gptoss.svg")
        fig.savefig(charts_dir / "rag_ladder_gptoss.png", dpi=150)
        plt.close(fig)

    # 4. Pair x run matrix for gpt-oss runs.
    matrix_runs = [r for r in gpt] + [r for r in rows if r["track"] == "repair"]
    all_pairs = sorted({p for r in matrix_runs for p in (r["pass_pairs"] + r["fail_pairs"])})
    if all_pairs and matrix_runs:
        import numpy as np
        from matplotlib.colors import ListedColormap
        mat = np.full((len(all_pairs), len(matrix_runs)), 1.0)  # 1 = not in run
        for j, r in enumerate(matrix_runs):
            for i, p in enumerate(all_pairs):
                if p in r["pass_pairs"]:
                    mat[i, j] = 2.0
                elif p in r["fail_pairs"]:
                    mat[i, j] = 0.0
        fig, ax = plt.subplots(figsize=(10, 7))
        ax.imshow(mat, cmap=ListedColormap(["#E45756", "#EEEEEE", "#54A24B"]), vmin=0, vmax=2, aspect="auto")
        ax.set_xticks(range(len(matrix_runs)))
        ax.set_xticklabels([r["run_id"].replace("gptoss20b-", "").replace("-think-low", "") for r in matrix_runs], rotation=45, ha="right", fontsize=7)
        ax.set_yticks(range(len(all_pairs)))
        ax.set_yticklabels(all_pairs, fontsize=7)
        ax.set_title("Pair x run matrix (green=pass, red=fail, grey=not in run)")
        fig.tight_layout()
        fig.savefig(charts_dir / "pair_run_matrix.svg")
        fig.savefig(charts_dir / "pair_run_matrix.png", dpi=150)
        plt.close(fig)

    # 5. Per-tier for best run.
    best = max((r for r in rows if r["denominator"] >= 20), key=lambda r: (r["score"], len(r["error_codes"])), default=None)
    if best and tiers:
        fig, ax = plt.subplots(figsize=(7, 4))
        names, vals = [], []
        for tier, pairs in tiers.items():
            passed = len([p for p in pairs if p in best["pass_pairs"]])
            names.append(tier)
            vals.append(f"{passed}/{len(pairs)}")
        ax.bar(names, [int(v.split("/")[0]) for v in vals], color="#4C78A8")
        for i, v in enumerate(vals):
            ax.text(i, int(v.split("/")[0]) + 0.05, v, ha="center", fontsize=9)
        ax.set_ylabel("passed")
        ax.set_title(f"Per-tier, best run {best['run_id']}")
        fig.tight_layout()
        fig.savefig(charts_dir / "tier_best_run.svg")
        fig.savefig(charts_dir / "tier_best_run.png", dpi=150)
        plt.close(fig)

    # 6. Failure categories for best run.
    if best and best["error_codes"]:
        counts = defaultdict(int)
        for code in best["error_codes"]:
            counts[f"{code} {ERROR_CATEGORIES.get(code, 'other')}"] += 1
        fig, ax = plt.subplots(figsize=(8, 4))
        items = sorted(counts.items(), key=lambda kv: -kv[1])
        ax.barh([k for k, _ in items][::-1], [v for _, v in items][::-1], color="#E45756")
        ax.set_xlabel("count")
        ax.set_title(f"Failure categories, best run {best['run_id']}")
        fig.tight_layout()
        fig.savefig(charts_dir / "failure_categories.svg")
        fig.savefig(charts_dir / "failure_categories.png", dpi=150)
        plt.close(fig)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--data", default="leptos-project/leptos-data", help="path to leptos-data directory")
    ap.add_argument("--out", default="leptos-project/docs", help="path to docs output directory")
    args = ap.parse_args()

    data_dir = Path(args.data)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    scoreboard = load_scoreboard(data_dir / "scoreboard.csv")
    manifests = load_manifests(data_dir / "runs")
    tiers = load_tiers(data_dir)
    rows = build_run_rows(scoreboard, manifests)

    write_run_tracks(rows, data_dir / "run_tracks.csv")
    (out_dir / "ATTRIBUTION.md").write_text(markdown_report(rows, tiers), encoding="utf-8")
    make_charts(rows, tiers, out_dir / "charts")

    print(f"runs: {len(rows)}")
    for r in rows:
        print(f"  {r['run_id']:<55} {r['track']:<7} {r['pass']}/{r['denominator']}")
    print(f"wrote {data_dir / 'run_tracks.csv'}")
    print(f"wrote {out_dir / 'ATTRIBUTION.md'}")


if __name__ == "__main__":
    main()
