# Pair metadata schema

Each `leptos-data/pairs/C*/pair.json` describes one React → Leptos training
example. The metadata is additive: existing `tags` remain unchanged for RAG and
reporting consumers, while normalized analysis fields sit alongside them.

## Analysis fields

| Field | Type | Meaning |
| --- | --- | --- |
| `concepts` | non-empty string array | Normalized concepts covered by the pair, using the taxonomy below. Unlike `tags`, names are analysis-oriented (`conditional-rendering`, not `conditional`). |
| `difficulty` | string | `foundational`, `basic`, `intermediate`, `advanced`, or `expert`. Initial migration maps T1–T5 to those values in order; later curation can override it. |
| `verified` | boolean | Whether the golden passed the compile gate with the recorded compiler version. Initial migration derives this from `compile_status == "pass"`. It does not imply behaviour verification. |
| `compiler_version` | string | Toolchain pin used for verification, currently `leptos-0.9.0-rc2`, read from `leptos-grade/Cargo.toml`. |

Example (`C125`):

```json
{
  "id": "C125",
  "tier": "T4",
  "split": "train",
  "concepts": [
    "async",
    "resource",
    "ownership",
    "conditional-rendering"
  ],
  "difficulty": "advanced",
  "verified": true,
  "compiler_version": "leptos-0.9.0-rc2"
}
```

The complete manifest retains its existing title, tags, source paths, compile
status, behaviour spec, split, source, LOC, and translation notes.

## Difficulty mapping

| Tier | Initial difficulty | Current pairs |
| --- | --- | ---: |
| T1 | foundational | 47 |
| T2 | basic | 33 |
| T3 | intermediate | 40 |
| T4 | advanced | 20 |
| T5 | expert | 6 |

Tier remains the corpus-design category. `difficulty` provides a shared
vocabulary for filtering and cross-dataset analysis and can be curated
independently later.

## Concept taxonomy

| Concept | Source tags / derivation |
| --- | --- |
| `state-management` | `signal`, `reducer` |
| `derived-state` | `memo`, `derived` |
| `side-effects` | `effect`, `lifecycle` |
| `lifecycle` | `lifecycle` |
| `async` | `async` |
| `resource` | `resource` |
| `timers` | `timer` |
| `conditional-rendering` | `conditional` |
| `interaction-state` | `disabled` |
| `list-rendering` | `list` |
| `input-handling` | `input`, `controlled`, `checkbox`, `radio`, `select` |
| `controlled-input` | `controlled` |
| `forms` | `form` |
| `event-handling` | `event` |
| `component-api` | `props`, `option-prop`, `default-prop` |
| `composition` | `children` |
| `callbacks` | `callback` |
| `context` | `context` |
| `persistence` | `storage` |
| `dynamic-attributes` | `class`, `style`, `attr` |
| `recursion` | `recursion` |
| `reducer` | `reducer` |
| `ownership` | Curated overrides and high-precision notes evidence: ownership/E0525/E0382/FnOnce, clone-per-branch or clone-into-closure, multi-closure moves, and shared `Copy` signals |

`C125` uses the curated concept list shown above. Other pairs are derived from
their tags and notes. Derived concepts are sorted; curated order is preserved.
New tags fall back to the tag name and fail validation until the taxonomy is
extended deliberately.

## Migration and validation

```bash
# Add missing fields; existing curated values are preserved. Re-running is a no-op.
python3 leptos-project/dataset_metadata.py migrate

# Validate required fields, types, vocabulary, id/directory match, verification
# consistency, and the current compiler pin.
python3 leptos-project/dataset_metadata.py check

# Emit the full analysis as JSON.
python3 leptos-project/dataset_metadata.py report
python3 leptos-project/dataset_metadata.py report --out /tmp/dataset_report.json

# Focused standard-library tests.
python3 -m unittest discover -s leptos-project/tests -v
```

The migration reads the Leptos pin from the grading crate and only writes a
manifest when its parsed content changes. Formatting is deterministic UTF-8
JSON with two-space indentation.

## Report dimensions

`dataset_metadata.py report` includes:

- pair, split, tier, difficulty, verification, and compiler-version counts;
- total concept counts and concept counts cross-tabulated by train/held-out;
- difficulty and verification cross-tabulated by split;
- `train_concepts_missing_from_heldout`, making referee coverage gaps explicit.

Current migration result: **146 pairs**, all verified with
`leptos-0.9.0-rc2`; 126 train and 20 held-out. Training concepts currently
absent from the held-out referee are `composition`, `controlled-input`,
`lifecycle`, `persistence`, `recursion`, and `reducer`. These are coverage gaps
to review when choosing future held-out examples, not validation failures.
