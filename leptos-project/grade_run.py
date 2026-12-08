import csv
import glob
import json
import os
import subprocess
import sys
from collections import defaultdict

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")
GRADED = os.path.join(ROOT, "leptos-grade", "src", "graded.rs")
SCOREBOARD = os.path.join(DATA, "scoreboard.csv")
GOLDEN = os.path.join(DATA, "pairs", "C001", "lib.rs")

run_id = sys.argv[1] if len(sys.argv) > 1 else "run-001-baseline-gptoss20b"
results_dir = os.path.join(DATA, "results", run_id)
outputs = sorted(glob.glob(os.path.join(results_dir, "*.rs")))
if not outputs:
    sys.exit(f"no outputs found in {results_dir}")

existing = set()
if os.path.exists(SCOREBOARD):
    with open(SCOREBOARD, newline="") as f:
        for row in csv.reader(f):
            if row and row[0] != "pair_id":
                existing.add((row[0], row[1]))

rows = []
per_tier = defaultdict(lambda: [0, 0])
failures = []
for out_path in outputs:
    cid = os.path.splitext(os.path.basename(out_path))[0]
    if (cid, run_id) in existing:
        print(cid, "skip (already in scoreboard)")
        continue
    meta = json.load(open(os.path.join(DATA, "pairs", cid, "pair.json")))
    open(GRADED, "w").write(open(out_path).read())
    proc = subprocess.run(
        ["cargo", "check", "--quiet"],
        cwd=os.path.join(ROOT, "leptos-grade"),
        capture_output=True,
    )
    ok = proc.returncode == 0
    rows.append([cid, run_id, "pass" if ok else "fail", "", 1 if ok else 0, ""])
    per_tier[meta["tier"]][1] += 1
    if ok:
        per_tier[meta["tier"]][0] += 1
    else:
        err = proc.stderr.decode(errors="replace").strip().splitlines()
        failures.append({
            "pair_id": cid,
            "tier": meta["tier"],
            "error": next((l for l in err if l.startswith("error")), ""),
        })
    print(cid, meta["tier"], "pass" if ok else "FAIL")

if not rows:
    open(GRADED, "w").write(open(GOLDEN).read())
    print("nothing new to grade; scoreboard and summary unchanged")
    sys.exit(0)

with open(SCOREBOARD, "a", newline="") as f:
    csv.writer(f).writerows(rows)

open(GRADED, "w").write(open(GOLDEN).read())

total_ok = sum(v[0] for v in per_tier.values())
total = sum(v[1] for v in per_tier.values())
summary = {
    "run_id": run_id,
    "overall": f"{total_ok}/{total}",
    "compile_pct": round(100.0 * total_ok / total, 1) if total else 0.0,
    "per_tier": {
        tier: {"pass": ok, "total": n, "pct": round(100.0 * ok / n, 1)}
        for tier, (ok, n) in sorted(per_tier.items())
    },
    "failures": failures,
}
with open(os.path.join(results_dir, "summary.json"), "w") as f:
    json.dump(summary, f, indent=2)

print(f"overall: {total_ok}/{total} ({summary['compile_pct']}%)")
for tier in sorted(per_tier):
    ok, n = per_tier[tier]
    print(f"  {tier}: {ok}/{n} ({100.0 * ok / n:.1f}%)")
print(f"summary written to {os.path.join(results_dir, 'summary.json')}")
