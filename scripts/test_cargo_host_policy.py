"""Owner retention settings apply across policy aliases and linked worktrees."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import cargo_host_policy as policies
import run_cargo_guarded as guard


class HostPolicyTests(unittest.TestCase):
    def test_alternate_policy_cannot_loosen_primary_checkout_settings(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / 'primary'
            scripts = root / 'scripts'
            scripts.mkdir(parents=True)
            base = scripts / policies.DEFAULT_POLICY.name
            base.write_bytes(policies.DEFAULT_POLICY.read_bytes())
            git = ['git', '-C', str(root)]
            subprocess.run([*git, 'init', '-q'], check=True)
            subprocess.run([*git, 'add', 'scripts'], check=True)
            subprocess.run([*git, '-c', 'user.name=Fixture', '-c', 'user.email=a@localhost',
                            'commit', '-qm', 'initial'], check=True)
            linked = Path(tmp) / 'linked'
            subprocess.run([*git, 'worktree', 'add', '-q', '--detach', str(linked)], check=True)
            base.with_name(policies.LOCAL_POLICY_NAME).write_text(json.dumps(
                dict(target_high_watermark_gib=55, task_target_retention=1)))
            alternate = linked / 'policy' / base.name
            alternate.parent.mkdir()
            alternate.symlink_to(base)
            override = alternate.with_name(policies.LOCAL_POLICY_NAME)
            with patch.object(policies, 'ROOT', linked):
                for requested, effective in [(None, 55), (80, 55), (12, 12)]:
                    override.write_text(json.dumps(dict(target_high_watermark_gib=requested,
                        task_target_retention=1000, lock_path='/tmp/unshared-test-lock')))
                    policy = policies.load_policy(alternate)
                    self.assertEqual(policy.target_high_watermark_bytes, effective * policies.GIB)
                    self.assertEqual(policy.lock_path, policies.load_policy(base).lock_path)
                    self.assertEqual(policy.task_target_retention, 1)
                self.assertEqual(policies.load_policy(linked / 'scripts' / base.name).target_high_watermark_bytes,
                                 55 * policies.GIB)

    def test_target_and_intermediate_build_directory_cannot_hide_under_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / 'target'
            evidence = target / 'held'
            evidence.mkdir(parents=True)
            (evidence / guard.EVIDENCE_MARKER).touch()
            with patch.object(guard, 'ROOT', root):
                with self.assertRaisesRegex(guard.ResourcePolicyError, 'evidence'):
                    guard.validate_output_directories(['cargo', 'build'], evidence/'nested')
                with self.assertRaisesRegex(guard.ResourcePolicyError, 'evidence'):
                    guard.validate_output_directories(['cargo', '--config',
                        f'build.build-dir="{evidence}/nested"', 'build'], target)

    def test_running_build_checks_actual_free_space_even_with_small_cache(self):
        from collections import namedtuple
        usage = namedtuple('Usage', 'free')(0)
        with patch.object(guard, 'retained_cache_size', return_value=1), \
             patch.object(guard.shutil, 'disk_usage', return_value=usage):
            with self.assertRaisesRegex(guard.ResourcePolicyError, 'filesystem reserve'):
                guard.running_cache_size(policies.load_policy(), guard.ROOT/'target')
