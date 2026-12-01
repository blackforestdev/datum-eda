#!/usr/bin/env python3
"""Hermetic tests for Datum's Cargo resource guard."""

from __future__ import annotations

import fcntl
from contextlib import nullcontext, redirect_stderr
import io
import json
import os
from pathlib import Path
import tempfile
import subprocess
import sys
import unittest
from dataclasses import replace
from unittest.mock import Mock, patch

import run_cargo_guarded as guard


class CargoResourceGuardTests(unittest.TestCase):
    def test_nested_child_refuses_before_waiting_on_parent_lock(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            lock_path = Path(directory) / "parent.lock"
            policy_path = Path(directory) / "policy.json"
            policy = json.loads(guard.DEFAULT_POLICY.read_text())
            policy["lock_path"] = str(lock_path)
            policy_path.write_text(json.dumps(policy))
            environment = guard.command_environment(
                dict(os.environ), "proof", guard.ROOT / "target", guard.load_policy()
            )
            with guard.acquire_lock(lock_path, 1):
                result = subprocess.run(
                    [sys.executable, str(guard.ROOT / "scripts/run_cargo_guarded.py"),
                     "--workload", "proof", "--policy", str(policy_path), "--check-only"],
                    env=environment, capture_output=True, text=True, timeout=3,
                )
        self.assertEqual(result.returncode, 75)
        self.assertIn("nested Cargo", result.stderr)
        self.assertNotIn("preflight", result.stderr)

    def policy(self, lock_path: Path) -> guard.ResourcePolicy:
        return guard.ResourcePolicy(
            lock_path=lock_path,
            lock_timeout_seconds=1,
            minimum_tmp_free_bytes=6 * guard.GIB,
            minimum_target_filesystem_free_bytes=20 * guard.GIB,
            target_soft_limit_bytes=20 * guard.GIB,
            target_high_watermark_bytes=40 * guard.GIB,
            forbid_tmp_target=True,
            proof_incremental=False,
            memory_containment=False,
        )

    def snapshot(
        self,
        target: Path,
        *,
        target_gib: int = 10,
        target_free_gib: int = 100,
        tmp_free_gib: int = 10,
    ) -> guard.ResourceSnapshot:
        return guard.ResourceSnapshot(
            target_dir=target,
            target_bytes=target_gib * guard.GIB,
            target_filesystem_free_bytes=target_free_gib * guard.GIB,
            tmp_free_bytes=tmp_free_gib * guard.GIB,
            available_memory_bytes=16 * guard.GIB,
        )

    def test_proof_target_on_tmp_is_refused(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        errors = guard.evaluate_resources(
            policy, self.snapshot(Path("/tmp/proof-target")), "proof"
        )
        self.assertTrue(any("must not reside on /tmp" in error for error in errors))

    def test_interactive_target_on_tmp_is_not_subject_to_proof_rule(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        errors = guard.evaluate_resources(
            policy, self.snapshot(Path("/tmp/interactive-target")), "interactive"
        )
        self.assertEqual(errors, [])

    def test_low_tmp_and_target_filesystem_reserves_are_refused(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        errors = guard.evaluate_resources(
            policy,
            self.snapshot(
                Path("/workspace/target"), target_free_gib=19, tmp_free_gib=5
            ),
            "proof",
        )
        self.assertEqual(len(errors), 2)
        self.assertTrue(any("/tmp reserve" in error for error in errors))
        self.assertTrue(any("target-filesystem reserve" in error for error in errors))

    def test_cache_size_warns_by_tier_and_refuses_above_ceiling(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        for size, message in [(10, None), (20, None), (21, "soft target"),
                              (40, "soft target"), (41, "high watermark")]:
            with self.subTest(cache_gib=size):
                snapshot = self.snapshot(Path("/workspace/target"), target_gib=size)
                errors = guard.evaluate_resources(policy, snapshot, "proof")
                self.assertEqual(len(errors), int(size > 40))
                warnings = guard.resource_warnings(policy, snapshot)
                self.assertEqual(len(warnings), int(message is not None))
                if message:
                    self.assertIn(message, warnings[0])

    def test_advisory_size_scan_tolerates_only_disappearing_paths(self) -> None:
        """A live run deleting files mid-scan must not fail advisory accounting.

        du exits nonzero naming the vanished paths while still totalling what
        it saw; only that failure shape is accepted. Permission or other I/O
        failures, including mixed with vanished paths, still raise.
        """
        def completed(stdout: str, stderr: str) -> subprocess.CompletedProcess:
            return subprocess.CompletedProcess(["du"], 1, stdout=stdout, stderr=stderr)

        vanished = "du: cannot access '/w/target/debug/tmp1': No such file or directory\n"
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory)
            with patch.object(guard.subprocess, "run",
                              return_value=completed("4096\t/w/target\n", vanished)):
                self.assertEqual(guard._tree_size(target), 4096)
            # The whole single argument vanished: no stdout, still advisory zero.
            with patch.object(guard.subprocess, "run",
                              return_value=completed("", vanished)):
                self.assertEqual(guard._tree_size(target), 0)
            denied = "du: cannot read directory '/w/target': Permission denied\n"
            for stderr in (denied, vanished + denied):
                with patch.object(guard.subprocess, "run",
                                  return_value=completed("4096\t/w/target\n", stderr)):
                    with self.assertRaises(subprocess.CalledProcessError):
                        guard._tree_size(target)

    def test_high_watermark_refuses_new_builds_after_rotation(self) -> None:
        """Both workloads enforce the ceiling, including private/archived output."""
        policy = self.policy(Path("/tmp/lock"))
        ceiling = policy.target_high_watermark_bytes
        target = (guard.ROOT / "target").resolve()
        for workload in ("proof", "interactive"):
            for size in (ceiling - 1, ceiling, ceiling + 1):
                for archived in (False, True):
                    with self.subTest(workload=workload, size=size, archived=archived):
                        snapshot = replace(
                            self.snapshot(target),
                            target_bytes=1 if archived else size,
                            retained_cache_bytes=size if archived else 0,
                        )
                        child = Mock(return_value=subprocess.CompletedProcess([], 17))
                        rotate = Mock(return_value=None)
                        stderr = io.StringIO()
                        with patch.dict(os.environ, {}, clear=True), \
                                patch.object(guard, "load_policy", return_value=policy), \
                                patch.object(guard, "acquire_lock", return_value=nullcontext()), \
                                patch.object(guard, "refuse_native_projects"), \
                                patch("cargo_build_rotation.ring_exceeded", return_value=False), \
                                patch.object(guard, "snapshot_resources", return_value=snapshot), \
                                patch.object(guard, "retire_product_binaries", return_value=False), \
                                patch.object(guard, "rotate_for_headroom", rotate), \
                                patch.object(guard.cargo_retention_watch, "run", child), \
                                redirect_stderr(stderr):
                            result = guard.main(["--workload", workload, "--", "cargo", "build"])
                        if size > ceiling:
                            self.assertEqual(result, 75)
                            child.assert_not_called()
                            rotate.assert_called_once()
                            self.assertIn("exceeds hard ceiling", stderr.getvalue())
                        else:
                            self.assertEqual(result, 17)
                            child.assert_called_once()
                            rotate.assert_not_called()

    def test_over_target_cache_still_refuses_insufficient_disk_reserves(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        snapshot = self.snapshot(Path("/workspace/target"), target_gib=41,
                                 target_free_gib=19, tmp_free_gib=5)
        errors = guard.evaluate_resources(policy, snapshot, "proof")
        self.assertEqual(len(errors), 3)
        self.assertTrue(any("/tmp reserve" in error for error in errors))
        self.assertTrue(any("target-filesystem reserve" in error for error in errors))

    def test_successful_safe_rotation_allows_build_after_fresh_measurement(self):
        policy = self.policy(Path("/tmp/lock"))
        target = (guard.ROOT / "target").resolve()
        before = self.snapshot(target, target_gib=41)
        after = self.snapshot(target, target_gib=39)
        child = Mock(return_value=subprocess.CompletedProcess([], 17))
        with patch.dict(os.environ, {}, clear=True), \
                patch.object(guard, "load_policy", return_value=policy), \
                patch.object(guard, "acquire_lock", return_value=nullcontext()), \
                patch.object(guard, "refuse_native_projects"), \
                patch.object(guard, "snapshot_resources", side_effect=[before, after]) as measure, \
                patch.object(guard, "retire_product_binaries", return_value=False), \
                patch.object(guard, "rotate_for_headroom", return_value="retired owned tree"), \
                patch.object(guard.cargo_retention_watch, "run", child), \
                redirect_stderr(io.StringIO()):
            result = guard.main(["--workload", "proof", "--", "cargo", "build"])
        self.assertEqual(result, 17)
        self.assertEqual(measure.call_count, 2)
        child.assert_called_once()

    def test_over_watermark_refuses_even_with_adequate_free_space(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        snapshot = self.snapshot(Path("/workspace/target"), target_gib=41)
        for workload in ("proof", "interactive"):
            self.assertTrue(any("hard ceiling" in error for error in
                                guard.evaluate_resources(policy, snapshot, workload)))

    def test_proof_environment_disables_incremental_compilation(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        environment = guard.command_environment(
            {"CARGO_INCREMENTAL": "1"}, "proof", Path("/disk/target"), policy
        )
        self.assertEqual(environment["CARGO_INCREMENTAL"], "0")
        self.assertEqual(environment["CARGO_TARGET_DIR"], "/disk/target")

    def test_interactive_environment_preserves_incremental_choice(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        environment = guard.command_environment(
            {"CARGO_INCREMENTAL": "1"},
            "interactive",
            Path("/disk/target"),
            policy,
        )
        self.assertEqual(environment["CARGO_INCREMENTAL"], "1")

    def test_second_guard_times_out_while_lock_is_held(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            lock_path = Path(directory) / "cargo.lock"
            with lock_path.open("a+", encoding="utf-8") as first:
                fcntl.flock(first.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
                with self.assertRaisesRegex(
                    guard.ResourcePolicyError, "timed out waiting"
                ):
                    with guard.acquire_lock(lock_path, 0.01):
                        self.fail("contended lock must not be acquired")

    def test_checked_in_policy_loads(self) -> None:
        policy = guard.load_policy()
        self.assertFalse(policy.proof_incremental)
        self.assertGreater(policy.target_soft_limit_bytes, 0)

    def test_small_selected_target_still_reports_total_retained_cache(self) -> None:
        policy = self.policy(Path("/tmp/lock"))
        snapshot = replace(
            self.snapshot(Path("/workspace/target/small"), target_gib=1),
            retained_cache_bytes=41 * guard.GIB,
        )
        for workload in ("proof", "interactive"):
            self.assertTrue(any("hard ceiling" in error for error in
                                guard.evaluate_resources(policy, snapshot, workload)))
        warnings = guard.resource_warnings(policy, snapshot)
        self.assertEqual(len(warnings), 1)
        self.assertIn("41.0 GiB retained", warnings[0])
        self.assertIn("watermark 40.0 GiB", warnings[0])
        self.assertIn("remaining overage refuses", warnings[0])

    def test_retained_cache_paths_include_archives_without_duplicate_targets(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / ".datum/agent-cargo-archive-old"
            archive.mkdir(parents=True)
            paths = guard.retained_cache_paths(root, root / "target/proof")
            self.assertEqual(set(paths), {root / "target", archive})
            external = root / "elsewhere"
            self.assertEqual(set(guard.retained_cache_paths(root, external)), {root / "target", archive, external})

    def test_same_git_worktree_and_legacy_copies_count_but_unrelated_outputs_do_not(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory)
            root, peer, unrelated = [base / name for name in ("repo", "worktree", "unrelated")]
            root.mkdir()
            subprocess.run(["git", "init", "-q", root], check=True)
            subprocess.run(["git", "-C", root, "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                            "-c", "commit.gpgsign=false", "commit", "--allow-empty", "-qm", "test: seed isolated worktree fixture",
                            "-m", "Create the finite registry used by resource accounting tests."], check=True)
            subprocess.run(["git", "-C", root, "worktree", "add", "--detach", "-q", peer], check=True)
            for path in (root / "target", peer / "target", unrelated / "target"):
                path.mkdir(parents=True)
                (path / "cache").write_bytes(b"build output")
            state = base / "state"
            legacy = state / "datum-qa-test"
            legacy.mkdir(parents=True)
            executable = root / "target/runtime"
            executable.write_bytes(b"\x7fELF\x02\x01" + b"\0" * 10 + b"\x02\0")
            executable.chmod(0o755)
            before = guard.retained_cache_size(root, root / "target", legacy_state=state)
            copied = legacy / "runtime"
            os.link(executable, copied)
            (legacy / "raw.json").write_bytes(b"raw evidence" * 10000)
            paths = guard.retained_cache_paths(root, root / "target", legacy_state=state)
            self.assertEqual(set(paths), {root / "target", peer / "target", copied})
            self.assertEqual(guard.retained_cache_size(root, root / "target", legacy_state=state), before)
            self.assertTrue((unrelated / "target/cache").exists())

    def test_worktree_registry_errors_and_legacy_symlinks_do_not_claim_complete_accounting(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / ".git").mkdir()
            with patch.object(guard.subprocess, "run", side_effect=subprocess.CalledProcessError(1, ["git"])):
                with self.assertRaises(subprocess.CalledProcessError):
                    guard.retained_cache_paths(root, root / "target")
            (root / ".git").rmdir()
            state = root / "state"
            state.mkdir()
            (state / "datum-qa-link").symlink_to(root, target_is_directory=True)
            with self.assertRaisesRegex(guard.ResourcePolicyError, "symlink"):
                guard.retained_cache_paths(root, root / "target", legacy_state=state)

    def test_private_runnable_copies_count_without_charging_raw_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            target.mkdir()
            elf = b"\x7fELF\x02\x01" + bytes(10) + b"\x02\x00" + bytes(4096)
            for name in ("codex-delivery", "schematic-interaction-qa"):
                archive = root / ".datum/scratch" / name
                bundle = archive / "closed-debug"
                bundle.mkdir(parents=True)
                executable = bundle / "datum-gui"
                executable.write_bytes(elf)
                executable.chmod(0o755)
                (bundle / "capture.png").write_bytes(bytes(8192))
                script = bundle / "driver.py"
                script.write_text("#!/usr/bin/python3\n")
                script.chmod(0o755)
                (bundle / "source.rs").write_bytes(elf)  # Non-runnable data.
                runtime = bundle / "runtime"
                runtime.mkdir()
                os.link(executable, runtime / "runnable-gui")
                raw = archive / "run104"
                raw.mkdir()
                (raw / "raw-proof").write_bytes(elf)
                (raw / "raw-proof").chmod(0o755)
                (bundle / "external-link").symlink_to(executable)
            copies = [root / ".datum/scratch" / name / "closed-debug/datum-gui"
                      for name in ("codex-delivery", "schematic-interaction-qa")]
            self.assertEqual(set(guard.retained_cache_paths(root, target)), {target, *copies,
                *(p.parent / "runtime/runnable-gui" for p in copies)})
            expected = guard._tree_size(target) + sum(p.stat().st_blocks * 512 for p in copies)
            self.assertEqual(guard.retained_cache_size(root, target), expected)
            # Hardlinking an archived companion must not inflate physical usage.
            os.link(copies[0], target / "datum-gui")
            expected = guard._tree_size(target) + copies[1].stat().st_blocks * 512
            self.assertEqual(guard.retained_cache_size(root, target / "nested"), expected)

    def test_workspace_pins_count_without_databases_evidence_or_duplicate_links(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            target.mkdir()
            workspace = root / ".datum/workspaces/task/bin"
            workspace.mkdir(parents=True)
            executable = workspace / "pinned-cli"
            executable.write_bytes(b"\x7fELF\x02\x01" + bytes(10) + b"\x02\x00" + bytes(8192))
            executable.chmod(0o755)
            os.link(executable, workspace / "same-inode")
            (workspace.parent / "library.sqlite").write_bytes(bytes(16384))
            (workspace.parent / "capture.png").write_bytes(bytes(16384))
            (workspace / "external").symlink_to(executable)
            expected = guard._tree_size(target) + executable.stat().st_blocks * 512
            self.assertEqual(guard.retained_cache_size(root, target), expected)
            os.link(executable, target / "datum-eda")
            self.assertEqual(guard.retained_cache_size(root, target), guard._tree_size(target))

    def test_mixed_fixture_data_is_excluded_from_both_guard_totals(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", root], check=True)
            target = root / "target"
            mixed = target / "historical-fixtures"
            mixed.mkdir(parents=True)
            executable = mixed / "pinned-cli"
            executable.write_bytes(b"\x7fELF\x02\x01" + bytes(10) + b"\x02\x00" + bytes(8192))
            executable.chmod(0o755)
            (mixed / "library.sqlite").write_bytes(b"SQLite format 3\0" + bytes(65536))
            (mixed / "migration.json").write_bytes(b"{}" + b" " * 32768)
            (mixed / "capture.png").write_bytes(bytes(32768))
            workspace = root / ".datum/workspaces/task"
            workspace.mkdir(parents=True)
            os.link(executable, workspace / "alias")
            expected = executable.stat().st_blocks * 512
            with patch.object(guard, "ROOT", root), patch.object(guard.Path, "home", return_value=root):
                snapshot = guard.snapshot_resources(target)
            self.assertEqual(snapshot.target_bytes, expected)
            self.assertEqual(snapshot.retained_cache_bytes, expected)
            self.assertGreater(guard._tree_size(target), expected)
            policy = replace(self.policy(Path("/tmp/lock")),
                             target_high_watermark_bytes=expected,
                             minimum_tmp_free_bytes=0,
                             minimum_target_filesystem_free_bytes=0)
            self.assertEqual(guard.evaluate_resources(policy, snapshot, "interactive"), [])
            another = mixed / "second-cli"
            another.write_bytes(executable.read_bytes())
            with patch.object(guard, "ROOT", root), patch.object(guard.Path, "home", return_value=root):
                snapshot = guard.snapshot_resources(target)
            self.assertTrue(any("hard ceiling" in error for error in
                                guard.evaluate_resources(policy, snapshot, "interactive")))

    def test_compiler_profiles_archives_and_custom_target_profiles_still_count(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for profile in (root / "debug", root / "aarch64-unknown-linux-gnu/release",
                            root / "custom/deps"):
                profile.mkdir(parents=True)
                (profile / "arbitrary-compiler-metadata").write_bytes(bytes(8192))
            (root / "custom/.fingerprint").mkdir()
            archive = root / "historical-cache/library.rlib"
            archive.parent.mkdir()
            archive.write_bytes(b"!<arch>\n" + bytes(8192))
            self.assertEqual(set(guard.build_output_paths(root)),
                             {root / "debug", root / "aarch64-unknown-linux-gnu/release",
                              root / "custom", archive})

    def test_flattened_compiler_archive_metadata_remains_charged(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / ".datum/agent-cargo-archive-test"
            incremental = archive / "incremental/engine/session"
            incremental.mkdir(parents=True)
            (incremental / "query-cache.bin").write_bytes(bytes(8192))
            (archive / "retained-migration.json").write_bytes(b"{}" + b" " * 32768)
            expected = guard._tree_size(archive / "incremental")
            self.assertEqual(guard.build_output_size([archive]), expected)
            self.assertEqual(guard.retained_cache_size(root, root / "target"), expected)


    def invoke(self, command, *, target=None, environment=None, cwd=None, explicit=True):
        target = (target or guard.ROOT / "target").resolve()
        policy = replace(guard.load_policy(), forbid_tmp_target=False, memory_containment=False)
        self.lock = Mock(return_value=nullcontext())
        self.preflight = Mock(return_value=self.snapshot(target))
        self.native_check = Mock()
        self.child = Mock(return_value=subprocess.CompletedProcess(command, 17))
        error = io.StringIO()
        args = ["--workload", "proof"]
        if explicit:
            args += ["--target-dir", str(target)]
        with patch.dict(os.environ, environment or {}, clear=True), \
                patch.object(guard, "ROOT", cwd or guard.ROOT), \
                patch.object(guard, "load_policy", return_value=policy), \
                patch.object(guard, "acquire_lock", self.lock), \
                patch("cargo_build_rotation.ring_exceeded", return_value=False), \
                patch.object(guard, "snapshot_resources", self.preflight), \
                patch.object(guard, "refuse_native_projects", self.native_check), \
                patch.object(guard.cargo_retention_watch, "run", self.child), \
                patch.object(guard.Path, "cwd", return_value=cwd or Path.cwd()), \
                redirect_stderr(error):
            result = guard.main([*args, "--", *command])
        return result, error.getvalue()

    def assert_early_refusal(self, command, **kwargs):
        result, message = self.invoke(command, **kwargs)
        self.assertEqual(result, 75)
        self.lock.assert_not_called()
        self.preflight.assert_not_called()
        self.native_check.assert_not_called()
        self.child.assert_not_called()
        return message

    def test_direct_separate_and_joined_target_conflicts_refuse_before_lock(self):
        for arguments in (["--target-dir", "/foreign/output"], ["--target-dir=/foreign/output"]):
            with self.subTest(arguments=arguments):
                self.assert_early_refusal(["cargo", "test", *arguments])

    def test_matching_direct_paths_preserve_exact_argv_and_child_exit(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            target.mkdir()
            (root / "target-link").symlink_to(target, target_is_directory=True)
            for arguments in (["--target-dir", "target"], ["--target-dir=target-link"]):
                with self.subTest(arguments=arguments):
                    command = ["cargo", "test", *arguments]
                    result, _ = self.invoke(command, target=target, cwd=root)
                    self.assertEqual(result, 17)
                    self.child.assert_called_once()
                    self.assertEqual(self.child.call_args.args[0], command)
                    self.preflight.assert_called_once_with(target)
                    env = self.child.call_args.kwargs["env"]
                    for key in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
                        self.assertEqual(env[key], str(target))
                    self.assertEqual(env["CARGO_INCREMENTAL"], "0")

    def test_config_inline_conflicts_joined_separate_and_quoted_keys(self):
        for argument in ('build.target-dir="/foreign/output"',
                         '"build"."target-dir"="/foreign/output"',
                         'build={build-dir="/foreign/output"}'):
            for flags in (["--config", argument], ["--config=" + argument]):
                with self.subTest(flags=flags):
                    self.assert_early_refusal(["cargo", *flags, "build"])

    def test_effective_config_precedence_allows_shadowed_mismatches(self):
        target = guard.ROOT / "target"
        matching = 'build.target-dir=' + json.dumps(str(target))
        commands = [
            ["cargo", "build", "--config", 'build.target-dir="/foreign/output"',
             "--config=" + matching],
            ["cargo", "build", "--config", 'build.target-dir="/foreign/output"',
             "--target-dir", str(target)],
        ]
        for command in commands:
            with self.subTest(command=command):
                result, _ = self.invoke(command, target=target)
                self.assertEqual(result, 17)
                self.assertEqual(self.child.call_args.args[0], command)
        self.assert_early_refusal(["cargo", "build", "--target-dir", str(target),
                                   "--config", 'build.build-dir="/foreign/output"'])

    def test_config_file_paths_are_relative_two_levels_above_file(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            config = root / "configs" / "special.toml"
            config.parent.mkdir()
            config.write_text('[build]\ntarget-dir="target"\nbuild-dir="target"\n')
            command = ["cargo", "build", "--config", "configs/special.toml"]
            self.assertEqual(self.invoke(command, target=root / "target", cwd=root)[0], 17)
            self.assert_early_refusal(command, target=config.parent / "target", cwd=root)
            config.write_text('[build]\ntarget-dir="/foreign/output"\n')
            self.assert_early_refusal(command, target=root / "target", cwd=root)

    def test_nested_includes_and_own_file_values_follow_cargo_precedence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            configs = root / ".cargo"
            configs.mkdir()
            (configs / "first.toml").write_text('[build]\ntarget-dir="/foreign/output"\n')
            (configs / "last.toml").write_text('[build]\ntarget-dir="target"\n')
            (configs / "nested.toml").write_text('include=["first.toml", "last.toml"]\n')
            config = configs / "extra.toml"
            config.write_text('include=["nested.toml", {path="missing.toml", optional=true}]\n')
            command = ["cargo", "build", "--config=.cargo/extra.toml"]
            self.assertEqual(self.invoke(command, target=root / "target", cwd=root)[0], 17)
            config.write_text('include=["first.toml"]\n[build]\ntarget-dir="target"\n')
            self.assertEqual(self.invoke(command, target=root / "target", cwd=root)[0], 17)
            config.write_text('include=["first.toml"]\n')
            self.assert_early_refusal(command, target=root / "target", cwd=root)
            config.write_text('include=["extra.toml"]\n')
            self.assert_early_refusal(command, target=root / "target", cwd=root)

    def test_build_directory_env_or_template_cannot_escape_measured_target(self):
        self.assert_early_refusal(["cargo", "build"],
                                   environment={"CARGO_BUILD_BUILD_DIR": "/foreign/intermediates"})
        self.assert_early_refusal(["cargo", "build", "--config",
                                   'build.build-dir="{workspace-root}/target"'])
        target = guard.ROOT / "target"
        command = ["cargo", "build", "--config", 'build.build-dir=' + json.dumps(str(target))]
        self.assertEqual(self.invoke(command, target=target,
                                    environment={"CARGO_BUILD_BUILD_DIR": "/shadowed/path"})[0], 17)

    def test_nested_intermediates_are_preserved_but_escaping_symlinks_refuse(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / "target"
            target.mkdir()
            (target / "escape").symlink_to(root / "outside", target_is_directory=True)
            for config in (False, True):
                command = ["cargo", "build"]
                environment = {"CARGO_BUILD_BUILD_DIR": "target/intermediate"}
                if config:
                    command += ["--config", 'build.build-dir="target/nested"']
                self.assertEqual(self.invoke(command, target=target, cwd=root, environment=environment)[0], 17)
                expected = target / ("nested" if config else "intermediate")
                self.assertEqual(self.child.call_args.kwargs["env"]["CARGO_BUILD_BUILD_DIR"], str(expected))
            self.assert_early_refusal(["cargo", "build"], target=target, cwd=root,
                                      environment={"CARGO_BUILD_BUILD_DIR": "target/escape"})

    def test_target_env_aliases_are_selected_and_canonicalized(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch.dict(os.environ, {"CARGO_BUILD_TARGET_DIR": "selected"}, clear=True), \
                    patch.object(guard.Path, "cwd", return_value=root):
                self.assertEqual(guard._target_from_arguments(None), root / "selected")
            with patch.dict(os.environ, {"CARGO_TARGET_DIR": "primary",
                                         "CARGO_BUILD_TARGET_DIR": "secondary"}, clear=True), \
                    patch.object(guard.Path, "cwd", return_value=root):
                self.assertEqual(guard._target_from_arguments(None), root / "primary")
                self.assertEqual(guard._target_from_arguments("explicit"), root / "explicit")
            self.invoke(["cargo", "build"], target=root / "target/explicit", cwd=root,
                        environment={"CARGO_TARGET_DIR": "primary", "CARGO_BUILD_TARGET_DIR": "secondary"})
            env = self.child.call_args.kwargs["env"]
            self.assertEqual(env["CARGO_TARGET_DIR"], env["CARGO_BUILD_TARGET_DIR"])

    def test_mocked_main_default_and_environment_selected_paths(self):
        self.assertEqual(self.invoke(["cargo", "metadata"], explicit=False)[0], 17)
        self.preflight.assert_called_once_with((guard.ROOT / "target").resolve())
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for key in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR"):
                with self.subTest(key=key):
                    result, _ = self.invoke(["cargo", "build"], target=root / "target/selected",
                                            cwd=root, environment={key: "target/selected"}, explicit=False)
                    self.assertEqual(result, 17)
                    self.preflight.assert_called_once_with(root / "target/selected")
                    self.assertEqual(self.child.call_args.kwargs["env"]["CARGO_TARGET_DIR"],
                                     str(root / "target/selected"))

    def test_external_selected_targets_and_symlink_escape_refuse_before_launch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "target").mkdir()
            (root / "target/escape").symlink_to(root / "elsewhere", target_is_directory=True)
            for path in (root / "elsewhere", root / "target/escape"):
                for key in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR"):
                    self.assert_early_refusal(["cargo", "build"], target=path, cwd=root,
                                              environment={key: str(path)}, explicit=False)
                self.assert_early_refusal(["cargo", "build"], target=path, cwd=root)

    def test_unrelated_configuration_metadata_and_post_separator_payload_stay_compatible(self):
        commands = [
            ["cargo", "metadata", "--no-deps", "--config", "net.offline=true"],
            ["cargo", "test", "--", "--target-dir=/foreign/output", "--config", "invalid TOML", "-Celsewhere"],
        ]
        for command in commands:
            with self.subTest(command=command):
                self.assertEqual(self.invoke(command)[0], 17)
                self.assertEqual(self.child.call_args.args[0], command)
        for flag in ("-C", "-Celsewhere"):
            message = self.assert_early_refusal(["cargo", flag, "elsewhere", "build"])
            self.assertIn("run the guard from the desired directory", message)

    def test_config_errors_do_not_echo_secrets_and_missing_values_refuse(self):
        secret = "unit-control-secret-do-not-print"
        for command in (["cargo", "build", "--config", 'http.proxy="' + secret],
                        ["cargo", "build", "--config", 'build.target-dir="/' + secret + '"'],
                        ["cargo", "build", "--config"], ["cargo", "build", "--target-dir", "--"]):
            with self.subTest(command=command):
                message = self.assert_early_refusal(command)
                self.assertNotIn(secret, message)


if __name__ == "__main__":
    unittest.main()
