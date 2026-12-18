# Behaviour Harness v1 — Native SSR Execution

Real execution of component code, not static pattern matching. Supplements
`behaviour_harness.py` (v0, static regex checks) and the compile-only gate.

## Why

The held-out 20 are the referee and "must not be compile-only" (original plan).
A translation can pass `cargo check` and still behave incorrectly. Example
caught by v1: run-410's C059 compiles cleanly but initializes `nums` to `[]`
instead of `[2, 4]`, rendering `n=0 sum=0 avg=0` instead of `n=2 sum=6 avg=3.0`.
v0's static checks pass that output; v1 fails it.

## Architecture

```
behaviour_v1.py                 driver (same CLI shape as v0)
leptos-data/behaviour_specs.json  structured specs for the held-out 20
leptos-behaviour/               execution crate (NOT the grading crate)
├── Cargo.toml                  leptos 0.9.0-rc2, default-features=false, features=["ssr"]
├── runner_template.rs          runner source; driver substitutes render fns
└── src/{main.rs,pair.rs,spec.json}  generated per pair (gitignored)
```

Per pair, the driver:
1. copies the lib.rs under test (golden or `results/<run_id>/<CID>.rs`) to `src/pair.rs`
2. generates `src/main.rs` from the template: one `render_N()` per spec render,
   each wrapped in an explicit `Owner` (required — see limitations)
3. `cargo run` (shared `CARGO_TARGET_DIR`, default `/tmp/behaviour-target`;
   override with `BEHAVIOUR_TARGET_DIR`)
4. parses tab-separated `RESULT` lines into JSON + Markdown reports

The grading crate (`leptos-grade`) is untouched: same pinned leptos version,
but this crate uses the `ssr` feature so components render to HTML natively —
no browser, no wasm required.

## Spec format

`behaviour_specs.json`, keyed by pair id:

```json
{
  "C013": {
    "renders": [
      {
        "name": "default",
        "view": "<pair::Parent />",
        "steps": [
          {"exec": "ssr", "action": "text_contains", "value": "Count: 0", "note": "..."},
          {"exec": "browser", "action": "click", "value": "button:has-text('Increment')", "note": "..."}
        ]
      }
    ]
  }
}
```

- `view`: the `view!` body used to render this variant. Prop variants are
  separate renders (e.g. C035 formal=true / formal=false).
- `exec: "ssr"` steps execute here against the initial render:
  `text_contains`, `text_not_contains` (against visible text, tags stripped),
  `raw_contains`, `raw_not_contains` (against raw HTML, for attributes like
  `disabled` / classes).
- `exec: "browser"` steps (`click`, `type`, post-interaction asserts) are
  recorded and reported as **deferred** — they execute in v2 (below).
- `skip_render: true` + `skip_reason`: pair is runtime-incompatible with
  native SSR; all steps reported deferred with the reason, no cargo run.
- Pair-level `notes` field records corpus discrepancies found during authoring.

Pair status: `pass` (all ssr steps pass, ≥1 ran) · `fail` (any ssr step
failed) · `error` (compile/run failure, stderr captured) · `deferred`
(no executable steps) · `no-spec` · `missing` (no output file for run).

## Usage

```bash
# sanity: goldens must pass every executable step (currently 17 pass / 3 deferred)
python3 leptos-project/behaviour_v1.py --goldens

# score a model run's held-out outputs
python3 leptos-project/behaviour_v1.py run-410-qwen7b-qlora-r16-e3

# subset while authoring specs
python3 leptos-project/behaviour_v1.py --goldens --only C013,C035
```

Reports: `leptos-data/results/<run_id>/behaviour_v1_report.{json,md}`
(goldens → `results/goldens-check/`). Exit code 1 if any pair fails/errors.

## Native SSR limitations (leptos 0.9.0-rc2, measured)

| Construct | Native SSR | Handling |
| --- | --- | --- |
| signals / Memo / Show / plain elements | works | executed |
| `<For>` lists | panics "no reactive owner" with bare `to_html()` | fixed: render inside explicit `Owner::new().with(...)` |
| `disabled` / dynamic class attributes | rendered in HTML | asserted via `raw_contains` |
| `Effect` | compiles; does not run during SSR | initial-state assertions only; effect-driven changes are browser steps |
| `set_interval` / `set_timeout` | compiles; callbacks don't run | initial-state assertions only (C078) |
| `AsyncDerived` | panics (no async executor) | C069, C089 deferred to v2 |
| `provide_context` / `use_context` | context does not propagate to child components under `to_html()` (minimal repro verified) | C072 deferred to v2 |

`error` status on a model run means "did not compile/run under SSR". The CSR
grading crate remains the authoritative compile metric; some SSR-only compile
differences are possible and are distinguishable via the captured stderr.

## Corpus findings during harness authoring

- **C085**: NL spec says filter 'a' → 2 of 4, but the React source yields 3 of
  4 (Banana, apple, date). Also the golden sorts with Rust byte-order while
  React uses `localeCompare`, so initial item ORDER differs (count does not).
  Recorded in the spec's `notes`; ssr steps assert order-independent facts.
- **C059** (run-410): wrong initial state in model output, caught above.

## v2 plan — interaction steps in CI

Deferred steps (77 across the held-out 20) need a browser runtime:

1. wasm-bindgen-test suite (or wasm-pack + Playwright) mounting each pair's
   lib.rs via CSR, executing `click` / `type` steps with DOM selectors from
   the spec `value` fields (`button:has-text('...')`, `input => text`).
2. Run in GitHub Actions (ubuntu runners include Chrome + system libraries;
   this sandbox lacks them and has no root — verified).
3. Context (C072) and AsyncDerived (C069, C089) pairs execute there too,
   converting their `skip_render` deferrals into real assertions.
4. `behaviour_status` then feeds scoreboard.csv alongside compile_status.
