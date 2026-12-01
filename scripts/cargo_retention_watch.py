"""Check retained Cargo output while a guarded command runs and when it exits."""

from __future__ import annotations

import math
import os
import select
import signal
import subprocess
import uuid
from contextlib import ExitStack


class RetentionLimitError(OSError):
    """The guarded build crossed its retained-output limit."""


def _signal_build(pid: int, unit: str | None, signum: signal.Signals) -> None:
    # The child has a private process group and the caller keeps it unreaped.
    # A named systemd scope also contains workers that change process groups.
    try:
        os.killpg(pid, signum)
    except ProcessLookupError:
        pass
    if unit is not None:
        # --collect can remove an empty scope before this command runs.
        result = subprocess.run(
            ["systemctl", "--user", "kill", "--kill-whom=all", f"--signal={signum.name}", unit],
            stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True,
            env={**os.environ, "LC_ALL": "C"}, timeout=10, check=False,
        )
        if result.returncode and "not loaded" not in result.stderr and "not found" not in result.stderr:
            raise OSError(f"could not signal owned Cargo scope {unit}: {result.stderr.strip()}")


def run(command, *, scope, env, limit_bytes, measure_bytes, poll_seconds=5.0):
    """Return the child status only after its final size has been checked.

    The caller holds its ordinary resource lock. Measurements use the same
    hardlink-aware accounting as admission. Between samples a build may
    temporarily exceed its ceiling. This monitor never removes any files.
    """
    if limit_bytes is None:
        return subprocess.run([*scope, *command], env=env, check=False)
    if poll_seconds <= 0:
        raise ValueError("retention sample interval must be positive")
    unit = f"datum-cargo-{uuid.uuid4().hex}.scope" if scope else None
    argv = [*scope, *([f"--unit={unit}"] if unit else []), *command]
    received = None

    def interrupted(signum, frame):
        nonlocal received
        received = signal.Signals(signum)

    with ExitStack() as cleanup:
        for signum in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
            cleanup.callback(signal.signal, signum, signal.signal(signum, interrupted))
        child = subprocess.Popen(argv, env=env, start_new_session=True)
        try:
            fd = os.pidfd_open(child.pid)
            cleanup.callback(os.close, fd)
            watcher = select.poll()
            watcher.register(fd, select.POLLIN)
            while True:
                exited = bool(watcher.poll(math.ceil(poll_seconds * 1000))) if not received else False
                if received:
                    _signal_build(child.pid, unit, received)
                    watcher.poll(1000)
                    _signal_build(child.pid, unit, signal.SIGKILL)
                    child.wait()
                    return subprocess.CompletedProcess(argv, 128 + received)
                used = measure_bytes()
                if used > limit_bytes:
                    phase = "at command exit" if exited else "during command execution"
                    raise RetentionLimitError(
                        f"retained Cargo output exceeds ceiling {phase}: "
                        f"{used} bytes retained; limit {limit_bytes} bytes"
                    )
                if exited and not received:
                    return subprocess.CompletedProcess(argv, child.wait())
        except BaseException:
            try:
                _signal_build(child.pid, unit, signal.SIGKILL)
            finally:
                child.wait()
            raise
