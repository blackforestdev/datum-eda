"""Exercise Cargo bin fingerprints, hardlinks and live ELF write admission."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import cargo_product_retention as retention


class ProductRetentionTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        subprocess.run(["git", "init", "-q", self.root], check=True)
        self.profile = self.root / "target/debug"
        (self.profile / "deps").mkdir(parents=True)
        self.now = 10**18
        self.current = self.binary("1000000000000000", newest=True)
        os.link(self.current, self.profile / "datum-gui")
        self.active = patch("manage_cargo_cache.active_processes", return_value=[])
        self.active.start()
        self.addCleanup(self.active.stop)

    def binary(self, tag, *, newest=False, kind="bin", identity=7):
        deps = self.profile / "deps" / ("datum_gui-" + tag)
        shutil.copy2("/bin/sleep", deps)
        when = self.now if newest else self.now - 10000
        os.utime(deps, ns=(when, when))
        fp = self.profile / ".fingerprint" / ("datum-gui-app-" + tag)
        fp.mkdir(parents=True)
        (fp / (kind + "-datum-gui.json")).write_text(json.dumps({"target": identity, "path": 5}))
        return deps

    def test_only_unheld_superseded_product_is_removed(self):
        old = self.binary("2000000000000000")
        test = self.binary("3000000000000000", kind="test-bin")
        copied = self.binary("4000000000000000")
        os.link(copied, self.root / "qa-copy")
        foreign = self.binary("5000000000000000", identity=6)
        newer = self.binary("6000000000000000", newest=True)
        held = self.binary("7000000000000000")
        sym = self.profile / "deps" / "datum_gui-8000000000000000"
        sym.symlink_to(held)
        unrelated = self.profile / "deps" / "demo-9000000000000000"
        unrelated.write_text("receipt")
        result = retention.retire_superseded(self.root, protect=[held])
        self.assertEqual(result["removed"], [str(old.relative_to(self.root))])
        self.assertFalse(old.exists())
        for kept in (self.current, test, copied, foreign, newer, held, sym, unrelated):
            self.assertTrue(kept.exists(), kept)
        self.assertEqual(result["deferred"], [])

    def test_running_obsolete_product_defers_and_retires_after_exit(self):
        old = self.binary("2000000000000000")
        process = subprocess.Popen([old, "30"])
        try:
            receipt = retention.retire_superseded(self.root)
            self.assertEqual(receipt["removed"], [])
            self.assertEqual(len(receipt["deferred"]), 1)
            self.assertTrue(old.exists())
        finally:
            process.terminate()
            process.wait()
        self.assertEqual(retention.retire_superseded(self.root)["removed"], [str(old.relative_to(self.root))])

    def test_held_qa_digest_and_missing_current_hardlink_retain_the_old_bin(self):
        import hashlib
        old = self.binary("2000000000000000")
        qa = self.root / "target/qa/held"
        qa.mkdir(parents=True)
        info = qa / "build-info.json"
        info.write_text(json.dumps({"build_retention": {"state":"retained"},
                                   "binary_sha256": {"datum-gui": hashlib.sha256(old.read_bytes()).hexdigest()}}))
        self.assertEqual(retention.retire_superseded(self.root)["removed"], [])
        info.unlink()
        (self.profile / "datum-gui").unlink()
        shutil.copy2(self.current, self.profile / "datum-gui")
        self.assertEqual(retention.retire_superseded(self.root)["removed"], [])
        self.assertTrue(old.exists())

    def install_test_workspace(self):
        (self.root / "Cargo.toml").write_text('[workspace]\nmembers = ["gui"]\n')
        (self.root / "gui").mkdir()
        (self.root / "gui/Cargo.toml").write_text('[package]\nname = "datum-gui-app"\n')

    def test_fresh_unit_retires_only_old_copies_of_exact_test_target(self):
        self.install_test_workspace()
        before_bin = self.binary("2000000000000000", kind="test-bin")
        integration = self.binary("3000000000000000", kind="test-integration-test")
        held = self.binary("4000000000000000", kind="test-bin")
        other = self.binary("5000000000000000", kind="test-bin", identity=15)
        linked = self.binary("6000000000000000", kind="test-bin")
        os.link(linked, self.root / "retained-current-input")
        command = ["cargo", "--config", "build.jobs=1", "test", "--no-run"]
        before = retention.test_snapshot(self.root, command)
        self.assertIn(before_bin, before)
        self.assertIsNone(retention.test_snapshot(self.root, ["cargo", "run", "--", "test"]))
        self.assertEqual(retention.retire_superseded(self.root, tests_before=before)["removed"], [])
        first = self.binary("7000000000000000", newest=True, kind="test-bin")
        second = self.binary("8000000000000000", newest=True, kind="test-bin")
        result = retention.retire_superseded(self.root, tests_before=before, protect=[held])
        self.assertEqual(result["removed"], [str(before_bin.relative_to(self.root))])
        for index in (integration, held, linked, other, first, second, self.current):
            self.assertTrue(index.exists(), index)

    def test_test_library_rebuild_retains_a_running_prior_unit(self):
        self.install_test_workspace()
        old = self.binary("2000000000000000", kind="test-lib")
        rebuilt = self.binary("3000000000000000", kind="test-lib")
        before = retention.test_snapshot(self.root, ["cargo", "test"])
        process = subprocess.Popen([old, "30"])
        try:
            replacement = self.root / "new-linked-test"
            shutil.copy("/bin/sleep", replacement)
            replacement.replace(rebuilt)
            result = retention.retire_superseded(self.root, tests_before=before)
            self.assertEqual(result["removed"], [])
            self.assertEqual(len(result["deferred"]), 1)
            self.assertTrue(old.exists())
        finally:
            process.terminate()
            process.wait()
        self.assertTrue(rebuilt.exists())



if __name__ == "__main__":
    unittest.main()
