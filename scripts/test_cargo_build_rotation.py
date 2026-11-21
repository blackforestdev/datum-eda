#!/usr/bin/env python3
"""Rotation must bound disposable build output without losing live work or evidence."""

from __future__ import annotations

import datetime as dt
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import cargo_build_rotation as rotation
import run_cargo_guarded as guard


def make_tree(root: Path, relative: str, *, when: dt.datetime | None = None, stamp: bool = True) -> Path:
    tree = root / relative
    (tree / "debug").mkdir(parents=True)
    (tree / "debug/artifact").write_bytes(b"x" * 64)
    (tree / ".rustc_info.json").write_text("{}")
    if stamp and when is not None:
        (tree / rotation.STAMP_NAME).write_text(
            json.dumps({"created": when.isoformat(), "last_used": when.isoformat(), "uses": 1})
        )
    return tree


def hours_ago(hours: float) -> dt.datetime:
    return rotation._now() - dt.timedelta(hours=hours)


class RotationPlanTests(unittest.TestCase):
    def setUp(self) -> None:
        import tempfile

        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.addCleanup(self.directory.cleanup)

    def test_nested_task_trees_rotate_and_the_newest_survive(self) -> None:
        """The depth-two QA namespace was countable but unreclaimable before this."""
        for index in range(5):
            make_tree(self.root, f"target/qa/task-{index}", when=hours_ago(48 + index))
        plan = rotation.plan(self.root, 2)
        retained = [item.relative for item in plan if item.reason is not None]
        evicted = [item.relative for item in plan if item.reason is None]
        self.assertEqual(retained, ["target/qa/task-0", "target/qa/task-1"])
        self.assertEqual(sorted(evicted), ["target/qa/task-2", "target/qa/task-3", "target/qa/task-4"])

    def test_shared_profiles_and_evidence_are_never_rotatable(self) -> None:
        for name in ("debug", "release", "proofs", "test-artifacts"):
            make_tree(self.root, f"target/{name}", when=hours_ago(900))
        self.assertEqual(rotation.rotatable_trees(self.root), [])

    def test_recent_use_outranks_position_so_live_work_survives(self) -> None:
        make_tree(self.root, "target/qa/newest", when=hours_ago(1))
        make_tree(self.root, "target/qa/in-flight", when=hours_ago(2))
        make_tree(self.root, "target/qa/stale", when=hours_ago(500))
        plan = {item.relative: item.reason for item in rotation.plan(self.root, 1)}
        self.assertIsNone(plan["target/qa/stale"])
        self.assertIn("used within", plan["target/qa/in-flight"] or "")

    def test_explicit_owner_hold_is_never_evicted(self) -> None:
        make_tree(self.root, "target/qa/keep", when=hours_ago(900))
        for index in range(2):
            make_tree(self.root, f"target/qa/other-{index}", when=hours_ago(100 + index))
        (self.root / "target/qa/keep/build-info.json").write_text(
            json.dumps({"build_retention": {"owner_hold": True}})
        )
        plan = {item.relative: item.reason for item in rotation.plan(self.root, 1)}
        self.assertEqual(plan["target/qa/keep"], "explicit owner hold")

    def test_the_active_build_target_is_protected_whatever_its_rank(self) -> None:
        make_tree(self.root, "target/qa/current", when=hours_ago(900))
        for index in range(2):
            make_tree(self.root, f"target/qa/other-{index}", when=hours_ago(100 + index))
        plan = {
            item.relative: item.reason
            for item in rotation.plan(self.root, 1, protect=(self.root / "target/qa/current",))
        }
        self.assertEqual(plan["target/qa/current"], "active build target")

    def test_unstamped_legacy_trees_still_rotate_on_mtime(self) -> None:
        import os

        for index in range(3):
            tree = make_tree(self.root, f"target/qa/legacy-{index}", stamp=False)
            moment = (rotation._now() - dt.timedelta(days=30 + index)).timestamp()
            os.utime(tree, (moment, moment))
        plan = rotation.plan(self.root, 1)
        self.assertEqual([item.basis for item in plan], ["mtime"] * 3)
        self.assertEqual(
            [item.relative for item in plan if item.reason is None],
            ["target/qa/legacy-1", "target/qa/legacy-2"],
        )

    def test_keeping_nothing_is_refused(self) -> None:
        with self.assertRaises(guard.ResourcePolicyError):
            rotation.plan(self.root, 0)


class RotationApplyTests(unittest.TestCase):
    def setUp(self) -> None:
        import tempfile

        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.addCleanup(self.directory.cleanup)
        for index in range(3):
            make_tree(self.root, f"target/qa/task-{index}", when=hours_ago(100 + index))

    def test_a_dry_run_removes_nothing(self) -> None:
        receipt = rotation.rotate(self.root, 1, lambda: [], lambda paths: [], apply=False)
        self.assertEqual(receipt["removed"], [])
        self.assertEqual(len(receipt["selected"]), 2)
        self.assertTrue((self.root / "target/qa/task-2").is_dir())

    def test_an_active_build_refuses_the_whole_rotation(self) -> None:
        with self.assertRaises(guard.ResourcePolicyError):
            rotation.rotate(self.root, 1, lambda: ["999 (cargo)"], lambda paths: [], apply=True)
        self.assertTrue((self.root / "target/qa/task-2").is_dir())

    def test_a_live_executable_in_a_selected_tree_refuses_the_rotation(self) -> None:
        with self.assertRaises(guard.ResourcePolicyError):
            rotation.rotate(self.root, 1, lambda: [], lambda paths: ["42 (/x/datum-gui)"], apply=True)
        self.assertTrue((self.root / "target/qa/task-2").is_dir())

    def test_applying_evicts_oldest_first_and_reports_bytes(self) -> None:
        receipt = rotation.rotate(self.root, 1, lambda: [], lambda paths: [], apply=True)
        self.assertEqual(sorted(receipt["removed"]), ["target/qa/task-1", "target/qa/task-2"])
        self.assertGreater(receipt["reclaimed_bytes"], 0)
        self.assertTrue((self.root / "target/qa/task-0").is_dir())
        self.assertFalse((self.root / "target/qa/task-2").exists())


class RunnableCopyTests(unittest.TestCase):
    def setUp(self) -> None:
        import tempfile

        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.addCleanup(self.directory.cleanup)

    def bundle(self, name: str, *, hours: float) -> Path:
        import os

        path = self.root / rotation.COPY_GROUPS[0] / name
        path.mkdir(parents=True)
        binary = path / "datum-gui"
        binary.write_bytes(b"\x7fELF" + b"y" * 128)
        binary.chmod(0o755)
        evidence = path / "manifest.json"
        evidence.write_text("{}")
        moment = (rotation._now() - dt.timedelta(hours=hours)).timestamp()
        os.utime(binary, (moment, moment))
        return path

    def test_evidence_survives_while_superseded_binaries_are_retired(self) -> None:
        bundles = [self.bundle(f"candidate-{index}", hours=100 + index) for index in range(3)]
        receipt = rotation.rotate_copies(self.root, 1, lambda: [], lambda paths: [], apply=True)
        self.assertEqual(len(receipt["removed"]), 2)
        self.assertTrue((bundles[0] / "datum-gui").is_file())
        for stale in bundles[1:]:
            self.assertFalse((stale / "datum-gui").exists())
            self.assertTrue((stale / "manifest.json").is_file(), "evidence must never be deleted")

    def test_recently_built_copies_are_protected(self) -> None:
        self.bundle("newest", hours=1)
        self.bundle("fresh", hours=2)
        self.bundle("old", hours=800)
        plan = {item.relative.split("/")[-1]: item.reason for item in rotation.plan_copies(self.root, 1)}
        self.assertIsNone(plan["old"])
        self.assertIn("built within", plan["fresh"] or "")

    def test_a_bundle_without_binaries_is_not_considered(self) -> None:
        path = self.root / rotation.COPY_GROUPS[0] / "evidence-only"
        path.mkdir(parents=True)
        (path / "capture.png").write_bytes(b"png")
        self.assertEqual(rotation.plan_copies(self.root, 1), [])


class StampTests(unittest.TestCase):
    def setUp(self) -> None:
        import tempfile

        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.addCleanup(self.directory.cleanup)

    def test_the_stamp_preserves_creation_and_counts_uses(self) -> None:
        tree = self.root / "target/qa/task"
        tree.mkdir(parents=True)
        rotation.touch_stamp(tree, workload="interactive", command="cargo test")
        created = rotation.read_stamp(tree)["created"]
        rotation.touch_stamp(tree, workload="interactive", command="cargo build")
        second = rotation.read_stamp(tree)
        self.assertEqual(second["created"], created)
        self.assertEqual(second["uses"], 2)
        self.assertEqual(second["command"], "cargo build")

    def test_stamping_a_missing_tree_never_fails_a_build(self) -> None:
        rotation.touch_stamp(self.root / "absent")

    def test_a_corrupt_stamp_falls_back_rather_than_raising(self) -> None:
        tree = self.root / "target/qa/task"
        tree.mkdir(parents=True)
        (tree / rotation.STAMP_NAME).write_text("not json")
        self.assertEqual(rotation.read_stamp(tree), {})
        self.assertEqual(rotation._ordering_time(tree)[1], "mtime")


if __name__ == "__main__":
    unittest.main()
