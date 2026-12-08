import glob
import json
import os
import sys

import requests

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")

MODEL = "gpt-oss:20b"
ENDPOINT = "http://localhost:11434/api/chat"
PROMPT = open(os.path.join(DATA, "prompts", "translate-v1.txt")).read()
RUN_ID = sys.argv[1] if len(sys.argv) > 1 else "run-001-baseline-gptoss20b"
OUT_DIR = os.path.join(DATA, "results", RUN_ID)
os.makedirs(OUT_DIR, exist_ok=True)

MANIFEST = os.path.join(DATA, "runs", f"{RUN_ID}.json")


def set_manifest_status(status):
    if not os.path.exists(MANIFEST):
        return
    with open(MANIFEST) as f:
        manifest = json.load(f)
    manifest["status"] = status
    with open(MANIFEST, "w") as f:
        json.dump(manifest, f, indent=2)


set_manifest_status("running")

heldout = [
    json.load(open(p))["id"]
    for p in glob.glob(os.path.join(DATA, "pairs", "*", "pair.json"))
    if json.load(open(p))["split"] == "heldout"
]

for cid in sorted(heldout):
    out_path = os.path.join(OUT_DIR, f"{cid}.rs")
    if os.path.exists(out_path):
        continue
    react = open(os.path.join(DATA, "pairs", cid, "App.tsx")).read()
    resp = requests.post(
        ENDPOINT,
        json={
            "model": MODEL,
            "messages": [
                {"role": "system", "content": PROMPT},
                {"role": "user", "content": react},
            ],
            "stream": False,
            "options": {"temperature": 0},
        },
        timeout=600,
    )
    resp.raise_for_status()
    answer = resp.json()["message"]["content"]
    open(out_path, "w").write(answer)
    print(cid, "done")

set_manifest_status("done")
print(f"{len(heldout)} held-out outputs in {OUT_DIR}")
