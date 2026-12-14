#!/usr/bin/env python3
"""Behaviour harness v0 for the held-out 20 (issue #9).

The pair.json `behaviour_test` fields are natural-language specs, so a full
browser/wasm test is out of scope for now. v0 does two things per pair:

1. Static structural checks: features required by App.tsx (inputs, click
   handlers, lists, conditionals, memos, timers, context, checkbox) must be
   present in the generated Rust, and known-bad patterns must be absent.
2. Emits the NL spec alongside each pair for human/LLM review
   (--judge pipes it to local Ollama for an LLM verdict).

A pair only gets behaviour_status=pass if it compiles AND all applicable
static checks pass.

Usage:
  python3 leptos-project/behaviour_harness.py run-701-gptoss20b-prompt-v5-rag-v2-think-low
  python3 leptos-project/behaviour_harness.py --goldens          # sanity: goldens should be ~100%
  python3 leptos-project/behaviour_harness.py <run_id> --judge --model gpt-oss:20b
"""

import argparse
import csv
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")

FORBIDDEN_RS = [
    "gloo", "wasm_bindgen", "reqwest", "create_signal", "RwSignal",
    "view! { cx", "create_effect", "create_resource(", "create_memo",
    "provide_context(cx", "use_context::<T>(cx",
]


def load_pairs():
    pairs = {}
    for name in sorted(os.listdir(os.path.join(DATA, "pairs"))):
        path = os.path.join(DATA, "pairs", name, "pair.json")
        if os.path.exists(path):
            pairs[name] = json.load(open(path))
    return pairs


def load_compile_status():
    status = {}
    with open(os.path.join(DATA, "scoreboard.csv"), newline="") as f:
        for row in csv.DictReader(f):
            status[(row["pair_id"], row["run_id"])] = row.get("compile_status", "")
    return status


def static_checks(cid, tsx, rs):
    """Return list of (check, applicable, passed, detail)."""
    checks = []

    def add(name, applicable, passed, detail=""):
        checks.append({"check": name, "applicable": applicable,
                       "passed": bool(passed), "detail": detail})

    n_inputs = len(re.findall(r"<(input|textarea)\b", tsx)) - tsx.count('type="checkbox"')
    add("inputs bound (prop:value + on:input + event_target_value)",
        n_inputs > 0,
        rs.count("prop:value") >= n_inputs and rs.count("on:input") >= n_inputs
        and "event_target_value" in rs,
        f"tsx inputs={n_inputs}, rs prop:value={rs.count('prop:value')} on:input={rs.count('on:input')}")

    has_checkbox = 'type="checkbox"' in tsx
    add("checkbox bound (prop:checked + on:change or event_target_checked)", has_checkbox,
        (not has_checkbox) or ("event_target_checked" in rs or ("prop:checked" in rs and "on:change" in rs)))

    n_clicks = tsx.count("onClick")
    add("click handlers (on:click)", n_clicks > 0,
        rs.count("on:click") >= 1 or "Callback" in rs,
        f"tsx onClick={n_clicks}, rs on:click={rs.count('on:click')}")

    add("list rendering uses <For>", ".map(" in tsx, "<For" in rs)
    add("memo uses Memo::new", "useMemo" in tsx, "Memo::new" in rs)
    add("timers use set_interval/set_timeout",
        ("setInterval" in tsx or "setTimeout" in tsx),
        ("set_interval" in rs or "set_timeout" in rs))
    add("context uses provide_context/use_context",
        ("createContext" in tsx or "useContext" in tsx),
        ("provide_context" in rs or "use_context" in rs))
    add("conditional rendering present",
        ("&&" in tsx or "?" in tsx), ("<Show" in rs or re.search(r"\bif\b", rs) is not None))

    labels = [s.strip() for s in re.findall(r">\s*([A-Za-z][A-Za-z0-9 +!.:'-]{1,30}?)\s*<", tsx)]
    labels = [s for s in labels if s and not s.startswith("{")]
    missing = [s for s in labels if s not in rs]
    add("visible text labels preserved", bool(labels), not missing,
        f"missing: {missing[:4]}" if missing else f"{len(labels)} labels ok")

    bad = [p for p in FORBIDDEN_RS if p in rs]
    add("no forbidden/old APIs", True, not bad, f"found: {bad}" if bad else "")
    return checks


def judge_pair(model, cid, tsx, rs, spec):
    import requests
    prompt = (
        "You are grading a Leptos 0.9.0-rc2 translation. React source, translated Rust, "
        f"and the behaviour spec follow.\n\nReact (App.tsx):\n{tsx}\n\nRust output:\n{rs}\n\n"
        f"Behaviour spec: {spec}\n\nDoes the Rust plausibly implement the spec when run? "
        "Answer PASS or FAIL plus one line of justification."
    )
    resp = requests.post(
        "http://localhost:11434/api/chat",
        json={"model": model,
              "messages": [{"role": "user", "content": prompt}],
              "stream": False, "options": {"temperature": 0.0}},
        timeout=300,
    )
    resp.raise_for_status()
    return resp.json()["message"]["content"].strip()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run_id", nargs="?", default=None)
    ap.add_argument("--goldens", action="store_true", help="run static checks against the golden lib.rs files")
    ap.add_argument("--judge", action="store_true", help="LLM-judge NL spec vs output (needs local Ollama)")
    ap.add_argument("--model", default="gpt-oss:20b")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    pairs = load_pairs()
    compile_status = load_compile_status()
    heldout = sorted(cid for cid, m in pairs.items() if m.get("split") == "heldout")

    if args.goldens:
        run_id = "goldens"
        outputs = {cid: open(os.path.join(DATA, "pairs", cid, "lib.rs")).read() for cid in heldout}
    else:
        if not args.run_id:
            ap.error("provide a run_id or --goldens")
        run_id = args.run_id
        res_dir = os.path.join(DATA, "results", run_id)
        if not os.path.isdir(res_dir):
            sys.exit(f"no results dir for {run_id}")
        outputs = {}
        for cid in heldout:
            p = os.path.join(res_dir, f"{cid}.rs")
            if os.path.exists(p):
                outputs[cid] = open(p).read()

    rows = []
    for cid in heldout:
        meta = pairs[cid]
        tsx = open(os.path.join(DATA, "pairs", cid, "App.tsx")).read()
        rs = outputs.get(cid, "")
        compiles = (compile_status.get((cid, run_id)) == "pass") if not args.goldens else True
        checks = static_checks(cid, tsx, rs) if rs else []
        applicable = [c for c in checks if c["applicable"]]
        passed = [c for c in applicable if c["passed"]]
        static_ok = bool(applicable) and len(passed) == len(applicable)
        behaviour = "pass" if (compiles and static_ok) else ("fail" if rs else "missing")
        judge = ""
        if args.judge and rs:
            try:
                judge = judge_pair(args.model, cid, tsx, rs, meta.get("behaviour_test", ""))
            except Exception as exc:
                judge = f"judge error: {exc}"
        rows.append({
            "pair_id": cid, "tier": meta.get("tier"), "title": meta.get("title"),
            "compile": "pass" if compiles else "fail",
            "static_checks": f"{len(passed)}/{len(applicable)}",
            "behaviour_status": behaviour,
            "failed_checks": [c["check"] + (f" ({c['detail']})" if c["detail"] else "")
                              for c in applicable if not c["passed"]],
            "behaviour_spec": meta.get("behaviour_test", ""),
            "llm_judge": judge,
        })

    n_pass = sum(1 for r in rows if r["behaviour_status"] == "pass")
    report = {"run_id": run_id, "behaviour_pass": f"{n_pass}/{len(rows)}", "components": rows}
    out_dir = os.path.join(DATA, "results", run_id) if not args.goldens else os.path.join(DATA, "results", "goldens-check")
    os.makedirs(out_dir, exist_ok=True)
    out = args.out or os.path.join(out_dir, "behaviour_report.json")
    with open(out, "w") as f:
        json.dump(report, f, indent=2)

    md = os.path.join(out_dir, "behaviour_report.md")
    with open(md, "w") as f:
        f.write(f"# Behaviour report: {run_id}\n\n**behaviour pass: {n_pass}/{len(rows)}** "
                f"(compile-pass AND all applicable static checks)\n\n")
        f.write("| Pair | Tier | Compile | Static | Behaviour | Failed checks | Spec |\n| --- | --- | --- | --- | --- | --- | --- |\n")
        for r in rows:
            f.write(f"| {r['pair_id']} | {r['tier']} | {r['compile']} | {r['static_checks']} | {r['behaviour_status']} "
                    f"| {'; '.join(r['failed_checks'])[:120]} | {r['behaviour_spec'][:80]} |\n")
            if r["llm_judge"]:
                f.write(f"\n  - LLM judge: {r['llm_judge'][:200]}\n")
    print(f"{run_id}: behaviour pass {n_pass}/{len(rows)}")
    for r in rows:
        if r["behaviour_status"] != "pass":
            print(f"  {r['pair_id']} {r['behaviour_status']}: {'; '.join(r['failed_checks'])[:110]}")
    print(f"wrote {out} and {md}")


if __name__ == "__main__":
    main()
