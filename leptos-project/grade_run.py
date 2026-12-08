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

run_id = sys.argv[1] if len(sys.argv) > 1 else "run-001-baseline-gptoss20b"
results_dir = os.path.join(DATA, "results", run_id)
outputs = sorted(glob.glob(os.path.join(results_dir, "*.rs")))
if not outputs:
    sys.exit(f"no outputs found in {results_dir}")

rows = []
per_tier = defaultdict(lambda: [0, 0])
for out_path in outputs:
    cid = os.path.splitext(os.path.basename(out_path))[0]
    meta = json.loads(open(os.path.join(DATA, "pairs", cid, "pair.json")))
    src = open(out_path).read()
    open(GRADED, "w").write(src)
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
    print(cid, meta["tier"], "pass" if ok else "FAIL")

with open(SCOREBOARD, "a", newline="") as f:
    csv.writer(f).writerows(rows)

total_ok = sum(v[0] for v in per_tier.values())
total = sum(v[1] for v in per_tier.values())
print(f"overall: {total_ok}/{total} ({100.0 * total_ok / total:.1f}%)")
for tier in sorted(per_tier):
    ok, n = per_tier[tier]
    print(f"  {tier}: {ok}/{n} ({100.0 * ok / n:.1f}%)")
