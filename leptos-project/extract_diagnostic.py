#!/usr/bin/env python3
"""Create a fence-extracted diagnostic copy of a run.

Primary scoring stays raw-output compile@1. This diagnostic strips a leading
markdown code fence and trailing fence so we can see whether the underlying
Rust would compile once format failure is removed.
"""
import json
import os
import re
import shutil
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")
RESULTS = os.path.join(DATA, "results")

if len(sys.argv) < 2:
    sys.exit("usage: python3 leptos-project/extract_diagnostic.py <run_id> [diagnostic_run_id]")

source_id = sys.argv[1]
diagnostic_id = sys.argv[2] if len(sys.argv) > 2 else f"{source_id}-extracted-diagnostic"
source_dir = os.path.join(RESULTS, source_id)
diagnostic_dir = os.path.join(RESULTS, diagnostic_id)

if not os.path.isdir(source_dir):
    sys.exit(f"source run not found: {source_dir}")
if os.path.exists(diagnostic_dir) and os.listdir(diagnostic_dir):
    sys.exit(f"diagnostic run already exists: {diagnostic_dir}")

os.makedirs(diagnostic_dir, exist_ok=True)
changed = []
unchanged = []

for name in sorted(os.listdir(source_dir)):
    if not name.endswith(".rs"):
        continue
    text = open(os.path.join(source_dir, name)).read()
    extracted = text.strip()
    # Remove one leading fence, e.g. ```rust, and one trailing fence.
    extracted = re.sub(r"^```[A-Za-z0-9_-]*\s*\n", "", extracted)
    extracted = re.sub(r"\n```\s*$", "", extracted)
    extracted = extracted.strip() + "\n"
    open(os.path.join(diagnostic_dir, name), "w").write(extracted)
    (changed if extracted != text else unchanged).append(name[:-3])

# Copy generation metadata if present so report_run.py can include latency/tokens.
metadata = os.path.join(source_dir, "generation_metadata.json")
if os.path.exists(metadata):
    shutil.copyfile(metadata, os.path.join(diagnostic_dir, "generation_metadata.json"))

manifest = {
    "run_id": diagnostic_id,
    "source_run_id": source_id,
    "diagnostic": "markdown fence extracted; not primary raw-output score",
    "changed_components": changed,
    "unchanged_components": unchanged,
}
with open(os.path.join(diagnostic_dir, "diagnostic_manifest.json"), "w") as f:
    json.dump(manifest, f, indent=2)

print(f"diagnostic run: {diagnostic_id}")
print(f"changed: {len(changed)} ({', '.join(changed) or 'none'})")
print(f"unchanged: {len(unchanged)} ({', '.join(unchanged) or 'none'})")
print(f"next: python3 leptos-project/grade_run.py {diagnostic_id}")
print(f"then: python3 leptos-project/report_run.py {diagnostic_id}")
