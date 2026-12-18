#!/usr/bin/env python3
"""Behaviour harness v1: native SSR execution of real component code.

Unlike v0 (static regex checks), v1 compiles the lib.rs under test into the
leptos-behaviour crate (leptos 0.9.0-rc2, ssr feature), renders the component
to HTML on a native target, and evaluates structured spec steps against that
render. No browser required.

Scope:
  - exec="ssr" steps (text_contains / text_not_contains / raw_contains /
    raw_not_contains) execute here against the initial render.
  - exec="browser" steps (click / type / post-interaction asserts) are
    reported as "deferred"; they run in the v2 wasm suite (CI), not here.

Pair status:
  pass          every executable (ssr) step passed, >=1 ssr step ran
  fail          any ssr step failed
  error         crate failed to compile/run (stderr captured)
  deferred      spec has no executable ssr steps
  no-spec       pair missing from behaviour_specs.json

Usage:
  python3 leptos-project/behaviour_v1.py --goldens
  python3 leptos-project/behaviour_v1.py run-410-qwen7b-qlora-r16-e3
"""

import argparse
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")
CRATE = os.path.join(ROOT, "leptos-behaviour")
TEMPLATE = os.path.join(CRATE, "runner_template.rs")
SPECS = os.path.join(DATA, "behaviour_specs.json")
TARGET_DIR = os.environ.get("BEHAVIOUR_TARGET_DIR", "/tmp/behaviour-target")


def load_pairs():
    pairs = {}
    for name in sorted(os.listdir(os.path.join(DATA, "pairs"))):
        path = os.path.join(DATA, "pairs", name, "pair.json")
        if os.path.exists(path):
            pairs[name] = json.load(open(path))
    return pairs


def gen_main(spec):
    template = open(TEMPLATE).read()
    fns, calls = [], []
    for i, render in enumerate(spec["renders"]):
        # Explicit Owner required: <For> panics with "no reactive owner" under
        # bare to_html() on native SSR (leptos 0.9.0-rc2).
        fns.append(
            f'fn render_{i}() -> String {{ let owner = Owner::new(); '
            f'owner.with(|| view! {{ {render["view"]} }}.to_html()) }}'
        )
        calls.append(f"render_{i}()")
    return (template
            .replace("{{RENDER_FNS}}", "\n\n".join(fns))
            .replace("{{RENDER_CALLS}}", ", ".join(calls)))


def run_pair(cid, meta, spec, rs_source):
    """Compile + execute one pair. Returns component report dict."""
    report = {"pair_id": cid, "title": meta.get("title"), "tier": meta.get("tier"),
              "status": None, "error": None, "renders": []}
    if not spec:
        report["status"] = "no-spec"
        return report
    if spec.get("notes"):
        report["notes"] = spec["notes"]
    if spec.get("skip_render"):
        reason = spec.get("skip_reason", "no reason given")
        report["status"] = "deferred"
        report["error"] = None
        report["skip_reason"] = reason
        n_deferred = 0
        for render in spec["renders"]:
            rreport = {"name": render.get("name", "default"), "steps": [], "html": ""}
            for si, step in enumerate(render["steps"]):
                rreport["steps"].append({
                    "step": si, "result": "deferred",
                    "action": step.get("action", ""), "value": step.get("value", ""),
                    "note": step.get("note", ""), "detail": reason,
                })
                n_deferred += 1
            report["renders"].append(rreport)
        report["steps"] = {"executed": 0, "failed": 0, "deferred": n_deferred}
        return report

    os.makedirs(os.path.join(CRATE, "src"), exist_ok=True)
    with open(os.path.join(CRATE, "src", "pair.rs"), "w") as f:
        f.write(rs_source)
    with open(os.path.join(CRATE, "src", "spec.json"), "w") as f:
        json.dump(spec, f)
    with open(os.path.join(CRATE, "src", "main.rs"), "w") as f:
        f.write(gen_main(spec))

    env = dict(os.environ, CARGO_TARGET_DIR=TARGET_DIR)
    try:
        proc = subprocess.run(["cargo", "run", "--quiet"], cwd=CRATE, env=env,
                              capture_output=True, text=True, timeout=600)
    except subprocess.TimeoutExpired:
        report["status"] = "error"
        report["error"] = "cargo run timed out after 600s"
        return report

    lines = proc.stdout.splitlines()
    summary = next((l for l in lines if l.startswith("SUMMARY")), None)
    if proc.returncode != 0 or not summary:
        report["status"] = "error"
        err_lines = [l for l in proc.stderr.splitlines() if l.startswith("error")]
        if err_lines:
            report["error"] = err_lines[0]
        else:
            tail = [l for l in proc.stderr.strip().splitlines() if l.strip()]
            report["error"] = tail[-1] if tail else "unknown error"
        return report

    steps_by_render = {}
    detail_by_render = {}
    for line in lines:
        parts = line.split("\t")
        if parts[0] == "RESULT":
            _, ri, si, result, action, value, *note = parts
            steps_by_render.setdefault(int(ri), []).append({
                "step": int(si), "result": result, "action": action,
                "value": value, "note": note[0] if note else "",
            })
        elif parts[0] == "DETAIL":
            _, ri, si, detail = parts
            detail_by_render[(int(ri), int(si))] = detail
        elif parts[0] == "RENDER":
            _, name, html = parts
            steps_by_render.setdefault("html", {})[name] = html

    n_ssr = n_fail = n_deferred = 0
    for ri, render in enumerate(spec["renders"]):
        rreport = {"name": render.get("name", "default"), "steps": []}
        for s in steps_by_render.get(ri, []):
            s["detail"] = detail_by_render.get((ri, s["step"]), "")
            rreport["steps"].append(s)
            if s["result"] == "deferred":
                n_deferred += 1
            else:
                n_ssr += 1
                if s["result"] == "fail":
                    n_fail += 1
        rreport["html"] = steps_by_render.get("html", {}).get(render.get("name", "default"), "")
        report["renders"].append(rreport)

    if n_fail:
        report["status"] = "fail"
    elif n_ssr == 0:
        report["status"] = "deferred"
    else:
        report["status"] = "pass"
    report["steps"] = {"executed": n_ssr, "failed": n_fail, "deferred": n_deferred}
    return report


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run_id", nargs="?", default=None)
    ap.add_argument("--goldens", action="store_true",
                    help="execute the golden lib.rs files (sanity: should be all pass)")
    ap.add_argument("--only", default=None, help="comma-separated pair ids to restrict to")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    pairs = load_pairs()
    specs = json.load(open(SPECS))
    heldout = sorted(cid for cid, m in pairs.items() if m.get("split") == "heldout")
    if args.only:
        heldout = [c for c in heldout if c in args.only.split(",")]

    if args.goldens:
        run_id = "goldens"
        out_dir = os.path.join(DATA, "results", "goldens-check")
    else:
        if not args.run_id:
            ap.error("provide a run_id or --goldens")
        run_id = args.run_id
        out_dir = os.path.join(DATA, "results", run_id)
        if not os.path.isdir(out_dir):
            sys.exit(f"no results dir for {run_id}")

    reports = []
    for cid in heldout:
        meta = pairs[cid]
        if args.goldens:
            src = os.path.join(DATA, "pairs", cid, "lib.rs")
        else:
            src = os.path.join(out_dir, f"{cid}.rs")
        if not os.path.exists(src):
            reports.append({"pair_id": cid, "title": meta.get("title"),
                            "status": "missing", "error": f"no {src}", "renders": []})
            print(f"{cid} missing", flush=True)
            continue
        rs_source = open(src).read()
        rep = run_pair(cid, meta, specs.get(cid), rs_source)
        reports.append(rep)
        print(f"{cid} {rep['status']}"
              + (f"  steps={rep.get('steps')}" if rep.get("steps") else "")
              + (f"  ERROR: {rep['error']}" if rep.get("error") else ""), flush=True)

    counts = {}
    for r in reports:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    step_totals = {"executed": 0, "failed": 0, "deferred": 0}
    for r in reports:
        for k in step_totals:
            step_totals[k] += r.get("steps", {}).get(k, 0)

    report = {"harness": "behaviour-v1-ssr", "run_id": run_id,
              "summary": {"pairs": len(reports), "by_status": counts, "steps": step_totals},
              "components": reports}
    os.makedirs(out_dir, exist_ok=True)
    out = args.out or os.path.join(out_dir, "behaviour_v1_report.json")
    with open(out, "w") as f:
        json.dump(report, f, indent=2)

    md = os.path.join(out_dir, "behaviour_v1_report.md")
    with open(md, "w") as f:
        f.write(f"# Behaviour v1 (native SSR execution): {run_id}\n\n")
        f.write(f"**Pairs:** {json.dumps(counts)}  \n")
        f.write(f"**Steps:** {step_totals['executed']} executed "
                f"({step_totals['failed']} failed), {step_totals['deferred']} deferred to browser (v2)\n\n")
        f.write("| Pair | Title | Status | Steps (exec/fail/deferred) | Failed assertions |\n")
        f.write("| --- | --- | --- | --- | --- |\n")
        for r in reports:
            st = r.get("steps", {})
            failed = []
            for render in r.get("renders", []):
                for s in render["steps"]:
                    if s["result"] == "fail":
                        failed.append(f"{s['action']} `{s['value']}`")
            f.write(f"| {r['pair_id']} | {r.get('title')} | {r['status']} "
                    f"| {st.get('executed', 0)}/{st.get('failed', 0)}/{st.get('deferred', 0)} "
                    f"| {'; '.join(failed)[:150]} |\n")
            if r.get("error"):
                f.write(f"\n  - error: {r['error'][:300]}\n")

    print(f"\n{run_id}: {json.dumps(counts)} steps={step_totals}")
    print(f"wrote {out} and {md}")
    sys.exit(1 if counts.get("fail") or counts.get("error") else 0)


if __name__ == "__main__":
    main()
