#!/usr/bin/env python3
"""Compiler-error repair pass for a graded run (multi-round, error-aware).

For each pair that failed `cargo check` in a source run, re-prompt the model
with the original App.tsx, its previous output, the condensed cargo error and
short error-specific fix recipes, then re-check the result. If it still fails,
feed the NEW error back (up to --rounds attempts), raising temperature a little
each retry so a retry is not a byte-for-byte repeat of the last attempt.

Outputs land in results/<run_id>/ as a new run that can be graded like any other
(`grade_run.py` stays the official grader). The in-loop check uses the same
`cargo check`, and a combined score (source passes + repaired passes) is written
to results/<run_id>/combined_summary.json. That score is "compile@1 + up to N
repair rounds", NOT compile@1: report it separately.

Examples:
  python3 leptos-project/repair_run.py run-502-gptoss20b-prompt-v4-rag-v1-think-low \
    --run-id run-901-gptoss20b-prompt-v6-rag-v2-repair --prompt translate-v6-ownership.txt \
    --model gpt-oss:20b --think-level low --rag-k 4 --rounds 3 \
    --rag-index leptos-project/leptos-data/rag/index-v2.json
  # ablation: same run without the error-specific recipes
  ... --no-hints
  # see the condensed error + recipes per pair without calling the model
  ... --hints-only
  python3 leptos-project/grade_run.py run-901-gptoss20b-prompt-v6-rag-v2-repair
"""

import argparse
import datetime
import hashlib
import json
import os
import re
import subprocess
import sys
import time

import requests

ROOT = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(ROOT, "leptos-data")
ENDPOINT = "http://localhost:11434/api/chat"
TAGS_ENDPOINT = "http://localhost:11434/api/tags"
GRADED = os.path.join(ROOT, "leptos-grade", "src", "graded.rs")
GOLDEN = os.path.join(DATA, "pairs", "C001", "lib.rs")
sys.path.insert(0, os.path.join(ROOT, "rag"))

ANSI = re.compile(r"\x1b\[[0-9;]*m")
MAX_HINTS = 4


# --------------------------------------------------------------------------
# cargo check
# --------------------------------------------------------------------------
def cargo_check(output_text):
    """Raw `cargo check` stderr for an output ("" if it compiles).

    graded.rs is always restored to the golden, even if this raises."""
    try:
        with open(GRADED, "w") as f:
            f.write(output_text)
        proc = subprocess.run(
            ["cargo", "check", "--quiet"],
            cwd=os.path.join(ROOT, "leptos-grade"),
            capture_output=True, text=True,
        )
    finally:
        with open(GRADED, "w") as f:
            f.write(open(GOLDEN).read())
    if proc.returncode == 0:
        return ""
    return proc.stderr.strip() or "cargo check failed with no stderr"


def condense_error(stderr, limit, max_blocks=3):
    """Keep whole `error` diagnostics (not warnings / trailer lines) up to `limit`
    characters, instead of cutting the raw text mid-diagnostic. The notes that
    say where a value was moved sit at the END of a diagnostic, so a blind
    prefix cut loses exactly the useful part."""
    text = ANSI.sub("", stderr or "").strip()
    if not text:
        return ""
    skip_prefixes = (
        "error: aborting", "error: could not compile",
        "Some errors have detailed", "For more information",
    )
    keep = []
    for block in re.split(r"\n\s*\n", text):
        s = block.lstrip()
        if s.startswith(skip_prefixes) or s.startswith("warning"):
            continue
        if s.startswith("error"):
            keep.append(block.strip())
    if not keep:
        return text[:limit]
    out, used = [], 0
    for block in keep[:max_blocks]:
        if out and used + len(block) > limit:
            break
        out.append(block[:limit])
        used += len(block)
    return "\n\n".join(out)


def error_codes(error):
    return list(dict.fromkeys(re.findall(r"error\[(E\d{4})\]", error)))


# --------------------------------------------------------------------------
# error-specific fix recipes
# --------------------------------------------------------------------------
ASYNC_SNIPPET = (
    "let results = AsyncDerived::new_unsync(move || { let q = query.get(); "
    "async move { if q.is_empty() { Vec::<String>::new() } else { "
    "vec![format!(\"{q} result A\"), format!(\"{q} result B\")] } } }); "
    "results.get() is None while loading and Some(vec) when ready: use "
    "<Show when=move || results.get().is_none()> for the loading text and "
    "<For each=move || results.get().unwrap_or_default() ...> for rows."
)


def hints_for(error, prev_code=""):
    """Short, concrete fix recipes keyed on what the compiler said."""
    hints = []

    def add(h):
        if h not in hints:
            hints.append(h)

    # ownership: the biggest failure family
    moved = list(dict.fromkeys(re.findall(r"(?:use|borrow) of moved value: `([^`]+)`", error)))
    for var in moved:
        add(
            "`" + var + "` is a non-Copy value used in more than one place (more than one closure, "
            "or a closure and the view). Renaming it or re-cloning under the same name does not fix "
            "this. Count every place `" + var + "` is used. For every place except the LAST, make a "
            "separate clone ABOVE the closures, named by role (for example `" + var + "_class`, `"
            + var + "_click`), and use each clone in exactly one place. The last place may use the "
            "original. Signals from signal(...) are Copy: never clone them."
        )
    if "E0525" in error or "only implements `FnOnce`" in error:
        add(
            "A closure given to <Show> (when/fallback/children), <For> or an event handler must be "
            "`Fn`. Inside that OUTER closure, make a fresh clone of each captured non-Copy value "
            "(`let text_fb = text.clone();`) BEFORE the inner `move` closure that needs it, and use "
            "only the clone inside the inner closure. This applies to <Show> fallback and children "
            "exactly as it does to <For> children."
        )

    # branch types
    if "`if` and `else` have incompatible types" in error or "`match` arms have incompatible types" in error:
        add(
            "Branches have different types. For different elements per branch use "
            "<Show when=move || cond fallback=move || view! { ... }>...</Show>. Otherwise end EVERY "
            "branch with `.into_any()`. Never use `.into_view()`. For text branches make both the "
            "same type, e.g. `.to_string()` on every branch (`\"x\".to_string()` vs `name.get()`)."
        )
    elif "E0308" in error:
        add(
            "Mismatched types: check each expression's type. Use `.to_string()` for &str to String, "
            "and `move || flag` (not `flag.get()`) for a plain bool prop."
        )
    if re.search(r"method `get` exists for type `bool`", error):
        add("`.get()` is only for signals. A plain bool/String prop is used directly: `move || formal`.")

    # unresolved names / forbidden APIs
    if "spawn_local" in error or "fetch" in error or "JsValue" in error or "`json`" in error:
        add(
            "`spawn_local` and `fetch` are not available. Do not use them and do not import anything "
            "except `leptos::prelude::*`. Replace fetch with synthetic data: " + ASYNC_SNIPPET
        )
    elif re.search(r"E0433|E0432|E0425", error):
        add(
            "Only `use leptos::prelude::*;` (and `use std::time::Duration;` for timers) are allowed. "
            "Remove every other import/crate reference. Use event_target_value(&ev) for inputs, and "
            "only current Leptos APIs (signal, Memo::new, Effect::new, Callback)."
        )

    # callbacks / inference
    if "E0593" in error or ("E0282" in error and "Callback" in prev_code) or "FnMut(MouseEvent)" in error:
        add(
            "A Callback closure ALWAYS takes exactly one argument, even Callback<()>: "
            "`Callback::new(move |_: ()| ...)` (annotate the type). A zero-argument `move || ...` "
            "fails. For shared state through context prefer providing the signal pair "
            "`(ReadSignal<T>, WriteSignal<T>)` via provide_context and calling the write signal "
            "directly instead of wrapping it in a Callback. on:click needs a closure "
            "(`move |_| cb.run(())`), not a Callback value."
        )
    elif "E0282" in error:
        add("Add explicit types where inference fails: closure parameter types, `collect::<Vec<_>>()`.")
    if "no method named `call`" in error:
        add("Callbacks are invoked with `callback.run(value)`, never `.call(value)`.")

    # React leaks / traits
    if re.search(r"no method named `key`", error):
        add("`key=` is not an attribute on elements. Remove it; `key` exists only on <For key=...>.")
    if "can't compare" in error or "PartialEq" in error:
        add("Add `#[derive(Clone, PartialEq)]` to compared structs, or use plain tuples such as (u32, String, bool) keyed by id.")

    # syntax
    if "unknown start of token: `" in error:
        add("The output contained markdown code fences or prose. Return raw Rust only; the first character is `use`.")
    if re.search(r"unclosed delimiter|unexpected closing delimiter|wrong close tag", error):
        add("Check that every `(`, `{` and `<tag>` in view! is closed in the right order.")
    if "is not a logical operator" in error:
        add("Use `||` and `&&`, not `or` / `and`. For string fallbacks use an explicit `if s.is_empty() { \"-\".to_string() } else { s }`.")

    return hints[:MAX_HINTS]


def build_user_message(react, current, error, hints, round_no, rounds):
    msg = (
        f"{react}\n\n"
        f"Your previous Leptos translation failed `cargo check` (leptos 0.9.0-rc2) "
        f"[repair attempt {round_no}/{rounds}] with:\n{error}\n\n"
        f"Previous output:\n{current}\n\n"
    )
    if hints:
        msg += "How to fix this kind of error:\n" + "\n".join(f"- {h}" for h in hints) + "\n\n"
    if round_no > 1:
        msg += (
            "Earlier repair attempts did not fix this. Making the same kind of edit again will fail "
            "again: change the structure of the code, not just names.\n\n"
        )
    msg += (
        "Fix the Rust so it passes `cargo check`. Return only raw Rust code - no markdown, "
        "no code fences, no explanations."
    )
    return msg


# --------------------------------------------------------------------------
# model call + per-pair loop
# --------------------------------------------------------------------------
def chat(args, system_prompt, user, temperature, seed):
    resp = requests.post(
        ENDPOINT,
        json={
            "model": args.model,
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user},
            ],
            "stream": False,
            "think": (args.think_level if args.think_level != "off" else False),
            "options": {
                "temperature": temperature,
                "seed": seed,
                "num_ctx": args.num_ctx,
                "num_predict": args.num_predict,
            },
        },
        timeout=600,
    )
    resp.raise_for_status()
    payload = resp.json()
    return payload["message"].get("content") or "", payload


def repair_pair(cid, react, prev, system_prompt, args):
    """Up to args.rounds repair attempts. Returns (text_or_None, record)."""
    stderr = cargo_check(prev)
    if not stderr:
        return prev, {"rounds_used": 0, "passed_in_loop": True, "rounds": [],
                      "note": "source output already compiles"}
    current, produced, passed, rounds = prev, False, False, []
    for r in range(1, args.rounds + 1):
        error = condense_error(stderr, args.max_error_chars)
        hints = [] if args.no_hints else hints_for(error, current)
        temperature = min(args.temperature + args.temp_step * (r - 1), 1.0)
        seed = args.seed + args.seed_step * (r - 1)
        rec = {
            "round": r, "temperature": temperature, "seed": seed,
            "error_codes": error_codes(error), "error_in": error, "hints": hints,
        }
        started = time.time()
        try:
            answer, payload = chat(
                args, system_prompt,
                build_user_message(react, current, error, hints, r, args.rounds),
                temperature, seed,
            )
        except Exception as exc:  # network/model failure: stop this pair, keep what we have
            rec["model_error"] = str(exc)
            rounds.append(rec)
            break
        rec["latency_seconds"] = round(time.time() - started, 3)
        rec["output_tokens"] = payload.get("eval_count")
        rec["done_reason"] = payload.get("done_reason")
        if not answer.strip():
            rec["empty_output"] = True
            rounds.append(rec)
            continue
        rec["changed"] = answer.strip() != current.strip()
        current, produced = answer, True
        stderr = cargo_check(answer)
        rec["passed"] = not stderr
        rounds.append(rec)
        if not stderr:
            passed = True
            break
    info = {"rounds_used": len(rounds), "passed_in_loop": passed, "rounds": rounds}
    return (current if produced else None), info


# --------------------------------------------------------------------------
def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("source_run_id")
    ap.add_argument("--run-id", default=None)
    ap.add_argument("--model", default="gpt-oss:20b")
    ap.add_argument("--prompt", default="translate-v6-ownership.txt")
    ap.add_argument("--think-level", choices=["low", "medium", "high", "off"], default="low", help="'off' sends think=false (for GGUF models whose template lacks thinking support)")
    ap.add_argument("--temperature", type=float, default=0.0, help="temperature of round 1")
    ap.add_argument("--temp-step", type=float, default=0.2, help="added per retry round (capped at 1.0)")
    ap.add_argument("--seed", type=int, default=42)
    ap.add_argument("--seed-step", type=int, default=1, help="added per retry round")
    ap.add_argument("--rounds", type=int, default=3, help="max repair attempts per pair")
    ap.add_argument("--max-error-chars", type=int, default=4000)
    ap.add_argument("--no-hints", action="store_true", help="ablation: skip error-specific recipes")
    ap.add_argument("--hints-only", action="store_true",
                    help="print condensed error + recipes per pair (needs cargo, no model call)")
    ap.add_argument("--num-ctx", type=int, default=8192)
    ap.add_argument("--num-predict", type=int, default=3000)
    ap.add_argument("--rag-k", type=int, default=0)
    ap.add_argument("--rag-index", default=os.path.join(DATA, "rag", "index-v1.json"))
    ap.add_argument("--user-reminder", default="")
    ap.add_argument("--only", default="", help="comma-separated pair IDs to repair (default: all failed)")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()
    if args.rounds < 1:
        print("--rounds must be >= 1", file=sys.stderr)
        return 1

    source_dir = os.path.join(DATA, "results", args.source_run_id)
    if not os.path.isdir(source_dir):
        print(f"source run not found: {source_dir}", file=sys.stderr)
        return 1
    run_id = args.run_id or f"{args.source_run_id}-repair"

    summary_path = os.path.join(source_dir, "summary.json")
    summary = json.load(open(summary_path)) if os.path.exists(summary_path) else {}
    failed = {f["pair_id"] for f in summary.get("failures", [])}
    outputs = sorted(f for f in os.listdir(source_dir) if f.endswith(".rs"))
    targets = [f[:-3] for f in outputs if (not failed or f[:-3] in failed)]
    if args.only:
        only = {c.strip() for c in args.only.split(",") if c.strip()}
        targets = [c for c in targets if c in only]
    if not targets:
        print("nothing to repair (no failed outputs found)")
        return 0

    prompt = open(os.path.join(DATA, "prompts", args.prompt)).read()
    prompt_hash = hashlib.sha256(prompt.encode()).hexdigest()

    print(f"run_id: {run_id}")
    print(f"source: {args.source_run_id}  repairing: {', '.join(targets)}")
    print(f"model: {args.model}  prompt: {args.prompt} sha256={prompt_hash}  rag_k: {args.rag_k}")
    print(f"rounds: {args.rounds}  hints: {'off' if args.no_hints else 'on'}  "
          f"temp: {args.temperature}+{args.temp_step}/round  max_error_chars: {args.max_error_chars}")
    if args.dry_run:
        print("dry run only; no cargo or Ollama calls made")
        return 0

    if args.hints_only:
        for cid in targets:
            prev = open(os.path.join(source_dir, f"{cid}.rs")).read()
            error = condense_error(cargo_check(prev), args.max_error_chars)
            print(f"\n===== {cid}  codes={error_codes(error)}  error_chars={len(error)}")
            print(error or "(compiles)")
            for h in hints_for(error, prev):
                print(f"  HINT: {h}")
        return 0

    rag_index = None
    if args.rag_k > 0:
        from retrieve import load_index
        rag_index = load_index(args.rag_index)

    try:
        tags = requests.get(TAGS_ENDPOINT, timeout=10)
        tags.raise_for_status()
    except Exception as exc:
        print(f"Ollama is not reachable at {TAGS_ENDPOINT}: {exc}", file=sys.stderr)
        return 1
    available = [m.get("name") for m in tags.json().get("models", [])]
    if args.model not in available:
        print(f"Model {args.model!r} not found. Available: {available}", file=sys.stderr)
        return 1

    out_dir = os.path.join(DATA, "results", run_id)
    os.makedirs(out_dir, exist_ok=True)
    manifest = {
        "run_id": run_id,
        "status": "running",
        "kind": "repair",
        "source_run_id": args.source_run_id,
        "model": args.model,
        "provider": "ollama-local",
        "prompt_file": f"leptos-data/prompts/{args.prompt}",
        "prompt_sha256": prompt_hash,
        "temperature": args.temperature,
        "temp_step": args.temp_step,
        "seed": args.seed,
        "seed_step": args.seed_step,
        "rounds": args.rounds,
        "hints": not args.no_hints,
        "max_error_chars": args.max_error_chars,
        "num_ctx": args.num_ctx,
        "num_predict": args.num_predict,
        "think": (args.think_level if args.think_level != "off" else False),
        "user_reminder": args.user_reminder or None,
        "rag": {
            "enabled": args.rag_k > 0,
            "k": args.rag_k,
            "index_version": rag_index.get("index_version") if rag_index else None,
        },
        "pair_ids": targets,
        "grader": "leptos-grade cargo check, leptos 0.9.0-rc2",
        "golden_set_version": open(os.path.join(DATA, "golden_version.txt")).read().strip(),
        "started_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    }
    manifest_path = os.path.join(DATA, "runs", f"{run_id}.json")
    with open(manifest_path, "w") as f:
        json.dump(manifest, f, indent=2)

    metadata_path = os.path.join(out_dir, "generation_metadata.json")
    # resume-safe: keep metadata of pairs finished in an earlier invocation
    metadata = json.load(open(metadata_path)) if os.path.exists(metadata_path) else {}

    for cid in targets:
        out_path = os.path.join(out_dir, f"{cid}.rs")
        if os.path.exists(out_path):
            print(cid, "skip (output exists)")
            continue
        react = open(os.path.join(DATA, "pairs", cid, "App.tsx")).read()
        prev = open(os.path.join(source_dir, f"{cid}.rs")).read()
        system_prompt = prompt
        retrieved = []
        if rag_index is not None:
            from retrieve import retrieve_context
            context, retrieved = retrieve_context(rag_index, react, k=args.rag_k, exclude_pair_id=cid)
            system_prompt = f"{prompt}\n\n{context}"
        if args.user_reminder:
            system_prompt += f"\n\n{args.user_reminder}"

        text, info = repair_pair(cid, react, prev, system_prompt, args)
        info["repair_of"] = args.source_run_id
        info["rag_retrieved"] = retrieved
        metadata[cid] = info
        with open(metadata_path, "w") as f:
            json.dump(metadata, f, indent=2, default=str)
        if text is None:
            print(f"{cid} NO OUTPUT after {info['rounds_used']} round(s)", file=sys.stderr)
            continue
        with open(out_path, "w") as f:
            f.write(text)
        status = "PASS" if info["passed_in_loop"] else "still failing"
        print(f"{cid} {status} after {info['rounds_used']} round(s)")

    # combined score: source passes + pairs repaired in the loop
    combined = None
    if failed:
        total = len(outputs)
        source_pass = total - len(failed & {f[:-3] for f in outputs})
        repaired = sum(1 for c in targets if metadata.get(c, {}).get("passed_in_loop"))
        combined = {
            "run_id": run_id,
            "source_run_id": args.source_run_id,
            "protocol": f"compile@1 + up to {args.rounds} repair round(s); not comparable to compile@1",
            "source_pass": source_pass,
            "repaired_pass": repaired,
            "total": total,
            "combined": f"{source_pass + repaired}/{total}",
            "still_failing": sorted(c for c in targets if not metadata.get(c, {}).get("passed_in_loop")),
        }
        with open(os.path.join(out_dir, "combined_summary.json"), "w") as f:
            json.dump(combined, f, indent=2)

    manifest["status"] = "generated"
    manifest["finished_at"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    with open(manifest_path, "w") as f:
        json.dump(manifest, f, indent=2)
    print(f"{len(targets)} pair(s) processed in {out_dir}")
    if combined:
        print(f"combined (source + repair): {combined['combined']}  still failing: {combined['still_failing']}")
    print(f"next: python3 leptos-project/grade_run.py {run_id}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
