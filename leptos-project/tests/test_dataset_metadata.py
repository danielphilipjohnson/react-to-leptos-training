import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import dataset_metadata as dm


class DatasetMetadataTests(unittest.TestCase):
    def setUp(self):
        self.tempdir = tempfile.TemporaryDirectory()
        self.root = Path(self.tempdir.name)
        self.pairs_dir = self.root / "pairs"
        self.pairs_dir.mkdir()
        self.grading_crate = self.root / "Cargo.toml"
        self.grading_crate.write_text(
            '[package]\nname = "grade"\n\n[dependencies]\nleptos = "0.9.0-rc2"\n'
        )

    def tearDown(self):
        self.tempdir.cleanup()

    def make_pair(self, pair_id="C999", **overrides):
        meta = {
            "id": pair_id,
            "tier": "T4",
            "title": "Example",
            "tags": ["signal", "conditional"],
            "golden_set_version": "v1",
            "react_source": f"pairs/{pair_id}/App.tsx",
            "leptos_golden": f"pairs/{pair_id}/lib.rs",
            "compile_status": "pass",
            "behaviour_test": None,
            "split": "train",
            "source": "handwritten",
            "react_loc": 10,
            "notes": "",
        }
        meta.update(overrides)
        pair_dir = self.pairs_dir / pair_id
        pair_dir.mkdir(exist_ok=True)
        path = pair_dir / "pair.json"
        path.write_text(json.dumps(meta, indent=2) + "\n")
        return path

    def test_migration_adds_metadata_and_is_idempotent(self):
        path = self.make_pair()
        changed, total, compiler = dm.migrate_dataset(
            self.pairs_dir, self.grading_crate
        )
        self.assertEqual(changed, ["C999"])
        self.assertEqual(total, 1)
        self.assertEqual(compiler, "leptos-0.9.0-rc2")
        meta = json.loads(path.read_text())
        self.assertEqual(
            meta["concepts"], ["conditional-rendering", "state-management"]
        )
        self.assertEqual(meta["difficulty"], "advanced")
        self.assertIs(meta["verified"], True)
        self.assertEqual(meta["compiler_version"], "leptos-0.9.0-rc2")
        migrated_text = path.read_text()
        changed_again, _, _ = dm.migrate_dataset(
            self.pairs_dir, self.grading_crate
        )
        self.assertEqual(changed_again, [])
        self.assertEqual(path.read_text(), migrated_text)

    def test_c125_uses_curated_example(self):
        path = self.make_pair(
            "C125",
            title="PollingStatus",
            tags=["signal", "effect", "timer", "async", "resource", "conditional"],
            notes="Polling pattern with effects and async resources.",
        )
        dm.migrate_dataset(self.pairs_dir, self.grading_crate)
        meta = json.loads(path.read_text())
        self.assertEqual(
            meta["concepts"],
            ["async", "resource", "ownership", "conditional-rendering"],
        )
        self.assertEqual(meta["difficulty"], "advanced")
        self.assertIs(meta["verified"], True)
        self.assertEqual(meta["compiler_version"], "leptos-0.9.0-rc2")

    def test_migration_preserves_existing_curation(self):
        path = self.make_pair(
            "C126",
            tier="T1",
            compile_status="fail",
            concepts=["async"],
            difficulty="expert",
            verified=False,
            compiler_version="leptos-0.8.0",
        )
        dm.migrate_dataset(self.pairs_dir, self.grading_crate)
        meta = json.loads(path.read_text())
        self.assertEqual(meta["concepts"], ["async"])
        self.assertEqual(meta["difficulty"], "expert")
        self.assertIs(meta["verified"], False)
        self.assertEqual(meta["compiler_version"], "leptos-0.8.0")

    def test_ownership_inference_is_precise(self):
        ownership = dm.derive_concepts(
            {"id": "C900", "tags": [], "notes": "String cloned per branch for Fn"}
        )
        self.assertIn("ownership", ownership)
        copy_button = dm.derive_concepts(
            {"id": "C901", "tags": [], "notes": "CopyButton label swap"}
        )
        self.assertNotIn("ownership", copy_button)
        shared_signals = dm.derive_concepts(
            {"id": "C902", "tags": [], "notes": "Signals are Copy across panes"}
        )
        self.assertIn("ownership", shared_signals)

    def test_report_cross_tabulates_and_finds_coverage_gaps(self):
        records = [
            {
                "id": "C001",
                "tier": "T1",
                "split": "train",
                "difficulty": "foundational",
                "concepts": ["state-management"],
                "verified": True,
                "compiler_version": "leptos-0.9.0-rc2",
            },
            {
                "id": "C002",
                "tier": "T4",
                "split": "train",
                "difficulty": "advanced",
                "concepts": ["async", "ownership"],
                "verified": True,
                "compiler_version": "leptos-0.9.0-rc2",
            },
            {
                "id": "C003",
                "tier": "T4",
                "split": "heldout",
                "difficulty": "advanced",
                "concepts": ["async"],
                "verified": True,
                "compiler_version": "leptos-0.9.0-rc2",
            },
        ]
        report = dm.build_report(records)
        self.assertEqual(report["pair_count"], 3)
        self.assertEqual(report["concept_counts"]["async"], 2)
        self.assertEqual(
            report["concept_counts_by_split"]["train"],
            {"async": 1, "ownership": 1, "state-management": 1},
        )
        self.assertEqual(
            report["concept_counts_by_split"]["heldout"], {"async": 1}
        )
        self.assertEqual(
            report["train_concepts_missing_from_heldout"],
            ["ownership", "state-management"],
        )
        self.assertEqual(
            report["difficulty_by_split"]["train"],
            {"advanced": 1, "foundational": 1},
        )

    def test_migrated_pair_passes_validation(self):
        self.make_pair()
        dm.migrate_dataset(self.pairs_dir, self.grading_crate)
        records, compiler, errors = dm.validate_dataset(
            self.pairs_dir, self.grading_crate
        )
        self.assertEqual(compiler, "leptos-0.9.0-rc2")
        self.assertEqual(errors, {})
        self.assertEqual(len(records), 1)

    def test_validation_rejects_verified_compile_mismatch(self):
        path = self.make_pair(compile_status="fail")
        dm.migrate_dataset(self.pairs_dir, self.grading_crate)
        meta = json.loads(path.read_text())
        meta["verified"] = True
        path.write_text(json.dumps(meta))
        records = dm.load_records(self.pairs_dir)
        errors = dm.validate_record(records[0], "leptos-0.9.0-rc2")
        self.assertIn("verified does not match compile_status", errors)

    def test_validation_rejects_non_string_concepts(self):
        path = self.make_pair()
        dm.migrate_dataset(self.pairs_dir, self.grading_crate)
        meta = json.loads(path.read_text())
        meta["concepts"] = [1]
        path.write_text(json.dumps(meta))
        records = dm.load_records(self.pairs_dir)
        errors = dm.validate_record(records[0], "leptos-0.9.0-rc2")
        self.assertIn("concepts must contain only strings", errors)

    def test_validation_rejects_missing_concepts_and_compiler_drift(self):
        path = self.make_pair()
        dm.migrate_dataset(self.pairs_dir, self.grading_crate)
        meta = json.loads(path.read_text())
        meta["concepts"] = []
        meta["compiler_version"] = "leptos-0.8.0"
        path.write_text(json.dumps(meta))
        records = dm.load_records(self.pairs_dir)
        errors = dm.validate_record(records[0], "leptos-0.9.0-rc2")
        self.assertTrue(any("concepts must be a non-empty array" in e for e in errors))
        self.assertTrue(any("compiler_version" in e for e in errors))


if __name__ == "__main__":
    unittest.main()
