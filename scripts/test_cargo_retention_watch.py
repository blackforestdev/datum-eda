"""Run small real processes through the disk retention monitor."""
from pathlib import Path
import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest

import cargo_retention_watch as watch


class RetentionWatchTests(unittest.TestCase):
    def test_quick_success_over_budget_fails_exit_check(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "output"
            with self.assertRaisesRegex(watch.RetentionLimitError, "at command exit"):
                watch.run([sys.executable, "-c", "import sys; open(sys.argv[1],'wb').write(b'abc')", out],
                          scope=[], env=os.environ, limit_bytes=2,
                          measure_bytes=lambda: out.stat().st_size, poll_seconds=5)

    def test_slow_build_and_its_worker_stop_on_breach(self):
        with tempfile.TemporaryDirectory() as directory:
            pid_path = Path(directory) / "worker"
            command = [
                sys.executable, "-c",
                "import subprocess,sys,time,pathlib; p=subprocess.Popen(['sleep','120']); "
                "pathlib.Path(sys.argv[1]).write_text(str(p.pid)); time.sleep(120)", pid_path,
            ]
            with self.assertRaisesRegex(watch.RetentionLimitError, "during command"):
                watch.run(command, scope=[], env=os.environ, limit_bytes=0,
                          measure_bytes=lambda: int(pid_path.exists()), poll_seconds=.025)
            worker = int(pid_path.read_text())
            for _ in range(50):
                stat = Path(f"/proc/{worker}/stat")
                try:
                    state = stat.read_text().split()[2]
                except FileNotFoundError:
                    break
                if state == "Z":
                    break
                time.sleep(.01)
            else:
                self.fail("the over-budget build's worker remained alive")

    def test_guard_termination_reaches_its_child(self):
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            ready, stopped = folder / "ready", folder / "stopped"
            worker = ("import pathlib,signal,sys,time; "
                      "signal.signal(signal.SIGTERM,lambda *a: "
                      "(pathlib.Path(sys.argv[2]).touch(), sys.exit(0))); "
                      "pathlib.Path(sys.argv[1]).touch(); time.sleep(120)")
            wrapper = ("import cargo_retention_watch as w,sys,os; "
                       "sys.exit(w.run(sys.argv[1:],scope=[],env=os.environ,limit_bytes=1,"
                       "measure_bytes=lambda:0,poll_seconds=.025).returncode)")
            with subprocess.Popen([sys.executable, "-c", wrapper, sys.executable, "-c",
                                   worker, ready, stopped],
                                  env={**os.environ, "PYTHONPATH": str(Path(__file__).resolve().parent)}) as proc:
                try:
                    for _ in range(200):
                        if ready.exists() or proc.poll() is not None:
                            break
                        time.sleep(.01)
                    self.assertTrue(ready.exists())
                    proc.terminate()
                    self.assertEqual(proc.wait(5), 128 + signal.SIGTERM)
                    self.assertTrue(stopped.exists())
                finally:
                    if proc.poll() is None:
                        proc.kill()

    def test_exact_limit_preserves_status_and_measurement_errors_refuse(self):
        command = [sys.executable, "-c", "raise SystemExit(17)"]
        result = watch.run(command, scope=[], env=os.environ, limit_bytes=3,
                           measure_bytes=lambda: 3)
        self.assertEqual(result.returncode, 17)

        def unavailable():
            raise OSError("cannot account for retained output")

        with self.assertRaisesRegex(OSError, "cannot account"):
            watch.run(["sleep", "120"], scope=[], env=os.environ, limit_bytes=3,
                      measure_bytes=unavailable, poll_seconds=.025)
