#!/usr/bin/env python3
"""Focused classification/removal checks for manage_evidence.py."""

from __future__ import annotations

import datetime as dt
import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import manage_evidence as reaper


def issue(issue_id: str, status: str, closed_at: str | None, pointer: str) -> str:
    record = {"id": issue_id, "status": status, "closed_at": closed_at,
              "title": f"evidence at .datum/scratch/{pointer}"}
    return json.dumps(record)


class ClassifyTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / ".datum" / "scratch").mkdir(parents=True)
        (self.root / ".beads").mkdir()
        (self.root / "specs").mkdir()
        self.now = dt.datetime(2026, 11, 21, tzinfo=dt.timezone.utc)
        for name in ("open-dir", "fresh-dir", "stale-dir", "orphan-dir", "pinned-dir"):
            d = self.root / ".datum" / "scratch" / name
            d.mkdir()
            (d / "x.json").write_text("{}")
        (self.root / ".beads" / "issues.jsonl").write_text("\n".join([
            issue("dat-a", "in_progress", None, "open-dir"),
            issue("dat-b", "closed", "2026-11-19T00:00:00.123456789Z", "fresh-dir"),
            issue("dat-c", "closed", "2026-09-01T00:00:00Z", "stale-dir"),
            issue("dat-d", "closed", "2026-09-01T00:00:00Z", "pinned-dir"),
        ]) + "\n")
        (self.root / "specs" / "active_frontier.json").write_text(
            json.dumps({"evidence": ".datum/scratch/pinned-dir/x.json"}))
        self.patches = [
            mock.patch.object(reaper, "ROOT", self.root),
            mock.patch.object(reaper, "SCRATCH", self.root / ".datum" / "scratch"),
        ]
        for p in self.patches:
            p.start()

    def tearDown(self) -> None:
        for p in self.patches:
            p.stop()
        self.tmp.cleanup()

    def states(self) -> dict[str, str]:
        rows, _ = reaper.classify(self.now, 30)
        return {r["name"]: r["state"] for r in rows}

    def test_classification_covers_all_five_states(self) -> None:
        self.assertEqual(self.states(), {
            "open-dir": "open", "fresh-dir": "retained", "stale-dir": "expired",
            "orphan-dir": "orphan", "pinned-dir": "pinned"})

    def test_frontier_pin_outranks_expired_closure(self) -> None:
        self.assertEqual(self.states()["pinned-dir"], "pinned")

    def test_nanosecond_and_z_timestamps_parse(self) -> None:
        self.assertIsNotNone(reaper.parse_when("2026-11-19T00:00:00.123456789Z"))
        self.assertIsNone(reaper.parse_when("not-a-date"))

    def test_remove_refuses_live_and_removes_only_selected_garbage(self) -> None:
        rows, malformed = reaper.classify(self.now, 30)
        with mock.patch.object(reaper.cache, "active_processes", return_value=[]):
            self.assertEqual(reaper.remove(rows, ["open-dir"], malformed), 1)
            self.assertTrue((self.root / ".datum/scratch/open-dir").exists())
            self.assertEqual(reaper.remove(rows, ["orphan-dir"], malformed), 0)
            self.assertFalse((self.root / ".datum/scratch/orphan-dir").exists())
            self.assertTrue((self.root / ".datum/scratch/stale-dir").exists())

    def test_remove_refuses_while_processes_active(self) -> None:
        rows, malformed = reaper.classify(self.now, 30)
        with mock.patch.object(reaper.cache, "active_processes",
                               return_value=["1 (cargo)"]):
            self.assertEqual(reaper.remove(rows, ["orphan-dir"], malformed), 1)
            self.assertTrue((self.root / ".datum/scratch/orphan-dir").exists())

    def test_malformed_export_line_refuses_all_removal(self) -> None:
        with (self.root / ".beads" / "issues.jsonl").open("a") as f:
            f.write("{this is not json\n")
        rows, malformed = reaper.classify(self.now, 30)
        self.assertEqual(malformed, 1)
        with mock.patch.object(reaper.cache, "active_processes", return_value=[]):
            self.assertEqual(reaper.remove(rows, ["orphan-dir"], malformed), 1)
        self.assertTrue((self.root / ".datum/scratch/orphan-dir").exists())

    def test_unknown_closure_date_is_retained_and_not_removable(self) -> None:
        d = self.root / ".datum" / "scratch" / "dateless-dir"
        d.mkdir()
        (d / "x.json").write_text("{}")
        with (self.root / ".beads" / "issues.jsonl").open("a") as f:
            f.write(issue("dat-e", "closed", "not-a-date", "dateless-dir") + "\n")
        rows, malformed = reaper.classify(self.now, 30)
        self.assertEqual({r["name"]: r["state"] for r in rows}["dateless-dir"],
                         "retained")
        with mock.patch.object(reaper.cache, "active_processes", return_value=[]):
            self.assertEqual(reaper.remove(rows, ["dateless-dir"], malformed), 1)
        self.assertTrue(d.exists())

    def test_unclassifiable_name_is_retained_never_orphan(self) -> None:
        d = self.root / ".datum" / "scratch" / "weird name+chars"
        d.mkdir()
        (d / "x.json").write_text("{}")
        rows, malformed = reaper.classify(self.now, 30)
        states = {r["name"]: r["state"] for r in rows}
        self.assertEqual(states["weird name+chars"], "retained")
        with mock.patch.object(reaper.cache, "active_processes", return_value=[]):
            self.assertEqual(reaper.remove(rows, ["weird name+chars"], malformed), 1)
        self.assertTrue(d.exists())

    def test_unreadable_frontier_fails_closed(self) -> None:
        (self.root / "specs" / "active_frontier.json").unlink()
        with self.assertRaises(SystemExit):
            reaper.classify(self.now, 30)


if __name__ == "__main__":
    unittest.main()
