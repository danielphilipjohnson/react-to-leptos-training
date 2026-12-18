#!/usr/bin/env python3
"""Migrate, validate, and analyse pair metadata without external dependencies."""

import argparse
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DEFAULT_PAIRS_DIR = ROOT / "leptos-data" / "pairs"
DEFAULT_GRADING_CRATE = ROOT / "leptos-grade" / "Cargo.toml"

DIFFICULTY_BY_TIER = {
    "T1": "foundational",
    "T2": "basic",
    "T3": "intermediate",
    "T4": "advanced",
    "T5": "expert",
}

TAG_CONCEPTS = {
    "signal": ("state-management",),
    "memo": ("derived-state",),
    "derived": ("derived-state",),
    "effect": ("side-effects",),
    "lifecycle": ("lifecycle", "side-effects"),
    "async": ("async",),
    "resource": ("resource",),
    "timer": ("timers",),
    "conditional": ("conditional-rendering",),
    "disabled": ("interaction-state",),
    "list": ("list-rendering",),
    "input": ("input-handling",),
    "controlled": ("input-handling", "controlled-input"),
    "checkbox": ("input-handling",),
    "radio": ("input-handling",),
    "select": ("input-handling",),
    "form": ("forms",),
    "event": ("event-handling",),
    "props": ("component-api",),
    "option-prop": ("component-api",),
    "default-prop": ("component-api",),
    "children": ("composition",),
    "callback": ("callbacks",),
    "context": ("context",),
    "storage": ("persistence",),
    "class": ("dynamic-attributes",),
    "style": ("dynamic-attributes",),
    "attr": ("dynamic-attributes",),
    "recursion": ("recursion",),
    "reducer": ("reducer", "state-management"),
}

CONCEPT_OVERRIDES = {
    "C125": ["async", "resource", "ownership", "conditional-rendering"],
}

OWNERSHIP_NOTES = re.compile(
    r"\bownership\b|\bE0525\b|\bE0382\b|\bFnOnce\b|"
    r"\bclone[sd]?[ -](?:into|per)\b|\bcloned BEFORE\b|"
    r"\bmulti-closure\b|\bmoved (?:value|closure)\b|"
    r"\bsignals are Copy\b|\bsignal pair\b[^.]*\bCopy\b",
    re.IGNORECASE,
)

CONCEPT_VOCABULARY = frozenset(
    concept
    for concepts in TAG_CONCEPTS.values()
    for concept in concepts
) | {"ownership", "conditional-rendering"}

DIFFICULTY_VOCABULARY = frozenset(DIFFICULTY_BY_TIER.values())
NEW_FIELDS = ("concepts", "difficulty", "verified", "compiler_version")
REQUIRED_FIELDS = (
    "id",
    "tier",
    "title",
    "tags",
    "concepts",
    "difficulty",
    "golden_set_version",
    "react_source",
    "leptos_golden",
    "compile_status",
    "verified",
    "compiler_version",
    "behaviour_test",
    "split",
    "source",
    "react_loc",
    "notes",
)
CONCEPT_NAME = re.compile(r"^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$")


def read_compiler_version(grading_crate):
    text = Path(grading_crate).read_text()
    match = re.search(r'(?m)^leptos\s*=\s*"([^"]+)"', text)
    if not match:
        match = re.search(
            r'(?m)^leptos\s*=\s*\{[^}]*?(?:version|tag)\s*=\s*"([^"]+)"',
            text,
        )
    if not match:
        raise ValueError(f"could not read leptos pin from {grading_crate}")
    version = match.group(1)
    if version.startswith("v"):
        version = version[1:]
    return f"leptos-{version}"


def derive_concepts(meta):
    pair_id = meta.get("id")
    if pair_id in CONCEPT_OVERRIDES:
        return list(CONCEPT_OVERRIDES[pair_id])
    concepts = set()
    for tag in meta.get("tags", []):
        concepts.update(TAG_CONCEPTS.get(tag, (tag,)))
    if OWNERSHIP_NOTES.search(meta.get("notes") or ""):
        concepts.add("ownership")
    return sorted(concepts)


def canonical_metadata(meta, compiler_version):
    tier = meta.get("tier")
    if tier not in DIFFICULTY_BY_TIER:
        raise ValueError(f"{meta.get('id')}: unknown tier {tier!r}")
    values = {
        "concepts": meta["concepts"] if "concepts" in meta else derive_concepts(meta),
        "difficulty": (
            meta["difficulty"]
            if "difficulty" in meta
            else DIFFICULTY_BY_TIER[tier]
        ),
        "verified": (
            meta["verified"]
            if "verified" in meta
            else meta.get("compile_status") == "pass"
        ),
        "compiler_version": meta.get("compiler_version", compiler_version),
    }
    result = {}
    for key, value in meta.items():
        if key in NEW_FIELDS:
            continue
        result[key] = value
        if key == "tags":
            result["concepts"] = values["concepts"]
            result["difficulty"] = values["difficulty"]
        elif key == "compile_status":
            result["verified"] = values["verified"]
            result["compiler_version"] = values["compiler_version"]
    for field in NEW_FIELDS:
        if field not in result:
            result[field] = values[field]
    return result


def pair_paths(pairs_dir):
    return sorted(Path(pairs_dir).glob("C*/pair.json"))


def migrate_dataset(pairs_dir, grading_crate):
    compiler_version = read_compiler_version(grading_crate)
    changed = []
    paths = pair_paths(pairs_dir)
    for path in paths:
        meta = json.loads(path.read_text())
        migrated = canonical_metadata(meta, compiler_version)
        if migrated != meta:
            path.write_text(json.dumps(migrated, indent=2, ensure_ascii=False) + "\n")
            changed.append(meta["id"])
    return changed, len(paths), compiler_version


def load_records(pairs_dir):
    records = []
    for path in pair_paths(pairs_dir):
        meta = json.loads(path.read_text())
        meta["_path"] = str(path)
        records.append(meta)
    return records


def validate_record(meta, compiler_version):
    errors = []
    pair_id = meta.get("id", "<missing id>")
    for field in REQUIRED_FIELDS:
        if field not in meta:
            errors.append(f"missing field: {field}")
    expected_id = Path(meta.get("_path", "")).parent.name
    if expected_id and pair_id != expected_id:
        errors.append(f"id {pair_id!r} does not match directory {expected_id!r}")
    if meta.get("tier") not in DIFFICULTY_BY_TIER:
        errors.append(f"unknown tier: {meta.get('tier')!r}")
    if meta.get("split") not in {"train", "heldout"}:
        errors.append(f"unknown split: {meta.get('split')!r}")
    if meta.get("difficulty") not in DIFFICULTY_VOCABULARY:
        errors.append(f"unknown difficulty: {meta.get('difficulty')!r}")
    if not isinstance(meta.get("verified"), bool):
        errors.append("verified must be a boolean")
    elif meta["verified"] != (meta.get("compile_status") == "pass"):
        errors.append("verified does not match compile_status")
    if meta.get("compiler_version") != compiler_version:
        errors.append(
            f"compiler_version {meta.get('compiler_version')!r} != current {compiler_version!r}"
        )
    concepts = meta.get("concepts")
    if not isinstance(concepts, list) or not concepts:
        errors.append("concepts must be a non-empty array")
    elif not all(isinstance(concept, str) for concept in concepts):
        errors.append("concepts must contain only strings")
    else:
        if len(set(concepts)) != len(concepts):
            errors.append("concepts contains duplicates")
        for concept in concepts:
            if not CONCEPT_NAME.fullmatch(concept):
                errors.append(f"invalid concept name: {concept!r}")
            elif concept not in CONCEPT_VOCABULARY:
                errors.append(f"concept not in taxonomy: {concept!r}")
    tags = meta.get("tags")
    if not isinstance(tags, list) or not all(isinstance(tag, str) for tag in tags):
        errors.append("tags must be an array of strings")
    if not isinstance(meta.get("react_loc"), int):
        errors.append("react_loc must be an integer")
    return errors


def validate_dataset(pairs_dir, grading_crate):
    compiler_version = read_compiler_version(grading_crate)
    records = load_records(pairs_dir)
    errors = {}
    for meta in records:
        record_errors = validate_record(meta, compiler_version)
        if record_errors:
            errors[meta.get("_path")] = record_errors
    return records, compiler_version, errors


def sorted_counts(counter):
    return dict(sorted(counter.items(), key=lambda item: (-item[1], item[0])))


def build_report(records):
    split_counts = collections.Counter(meta["split"] for meta in records)
    tier_counts = collections.Counter(meta["tier"] for meta in records)
    difficulty_counts = collections.Counter(meta["difficulty"] for meta in records)
    compiler_counts = collections.Counter(meta["compiler_version"] for meta in records)
    concept_counts = collections.Counter()
    concepts_by_split = collections.defaultdict(collections.Counter)
    difficulty_by_split = collections.defaultdict(collections.Counter)
    verified_by_split = collections.defaultdict(collections.Counter)
    for meta in records:
        split = meta["split"]
        concept_counts.update(meta["concepts"])
        concepts_by_split[split].update(meta["concepts"])
        difficulty_by_split[split][meta["difficulty"]] += 1
        verified_by_split[split][str(meta["verified"]).lower()] += 1
    train_concepts = set(concepts_by_split.get("train", {}))
    heldout_concepts = set(concepts_by_split.get("heldout", {}))
    return {
        "pair_count": len(records),
        "split_counts": dict(sorted(split_counts.items())),
        "tier_counts": dict(sorted(tier_counts.items())),
        "difficulty_counts": sorted_counts(difficulty_counts),
        "verification_counts": {
            "verified": sum(1 for meta in records if meta["verified"]),
            "unverified": sum(1 for meta in records if not meta["verified"]),
        },
        "compiler_versions": dict(sorted(compiler_counts.items())),
        "concept_counts": sorted_counts(concept_counts),
        "concept_counts_by_split": {
            split: dict(sorted(counts.items()))
            for split, counts in sorted(concepts_by_split.items())
        },
        "difficulty_by_split": {
            split: dict(sorted(counts.items()))
            for split, counts in sorted(difficulty_by_split.items())
        },
        "verified_by_split": {
            split: dict(sorted(counts.items()))
            for split, counts in sorted(verified_by_split.items())
        },
        "train_concepts_missing_from_heldout": sorted(train_concepts - heldout_concepts),
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)
    for command in ("migrate", "check", "report"):
        subparser = subparsers.add_parser(command)
        subparser.add_argument("--pairs-dir", type=Path, default=DEFAULT_PAIRS_DIR)
        subparser.add_argument("--grading-crate", type=Path, default=DEFAULT_GRADING_CRATE)
        if command == "report":
            subparser.add_argument("--out", type=Path)
    args = parser.parse_args(argv)

    if args.command == "migrate":
        changed, total, compiler_version = migrate_dataset(
            args.pairs_dir, args.grading_crate
        )
        print(
            f"migrated {len(changed)}/{total} pairs; compiler={compiler_version}"
        )
        if changed:
            print("changed: " + ", ".join(changed))
        return 0

    records, compiler_version, errors = validate_dataset(
        args.pairs_dir, args.grading_crate
    )
    if args.command == "check":
        for path, record_errors in errors.items():
            for error in record_errors:
                print(f"{path}: {error}", file=sys.stderr)
        if errors:
            print(f"invalid pairs: {len(errors)}/{len(records)}", file=sys.stderr)
            return 1
        print(f"OK: {len(records)} pairs; compiler={compiler_version}")
        return 0

    if errors:
        for path, record_errors in errors.items():
            for error in record_errors:
                print(f"{path}: {error}", file=sys.stderr)
        return 1
    report = build_report(records)
    rendered = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        args.out.write_text(rendered)
        print(f"wrote {args.out}")
    else:
        print(rendered, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
