"""Retire superseded shared Datum binaries and freshly replaced workspace tests.

The caller holds the guard lock at an idle build boundary. The current
top-level Cargo hard link identifies which product binary to keep. Tests have
no equivalent link, so retirement requires observing a new executable from a
successful test build of the same workspace package and Cargo target.
"""
from contextlib import ExitStack
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tomllib

import cargo_cache_metadata as metadata
import cargo_qa_retention as retention
import run_cargo_guarded as guard


PRODUCTS = {
    "datum-gui": "datum-gui-app",
    "datum-eda": "datum-eda-cli",
    "eda-engine-daemon": "eda-engine-daemon",
}


def _held_digests(target: Path) -> set[str]:
    digests = set()
    for info in (target / "qa").glob("*/build-info.json"):
        if info.resolve() != info:
            raise ValueError(f"unverifiable QA registration: {info}")
        record = json.loads(info.read_text())
        held = record.get("build_retention", {})
        if held.get("state") != "released" or held.get("owner_hold"):
            digests.update(record["binary_sha256"].values())
    return digests


def _fingerprint(profile: Path, binary: str, tag: str):
    directory = profile / ".fingerprint" / f"{PRODUCTS[binary]}-{tag}"
    file = directory / f"bin-{binary}.json"
    if (not file.is_file() or file.resolve() != file or (directory / guard.EVIDENCE_MARKER).exists()
            or any(directory.glob("test-*.json"))):
        return None
    try:
        doc = json.loads(file.read_text())
    except (OSError, ValueError):
        return None
    if isinstance(doc, dict) and type(doc.get("target")) is int and type(doc.get("path")) is int:
        return doc["target"], doc["path"]
    return None


def _candidates(profile: Path, binary: str):
    top = profile / binary
    deps = profile / "deps"
    if (not top.is_file() or top.resolve() != top or not deps.is_dir() or deps.resolve() != deps
            or (profile / guard.EVIDENCE_MARKER).exists() or (deps / guard.EVIDENCE_MARKER).exists()):
        return
    installed = top.stat()
    if installed.st_nlink < 2 or installed.st_uid != os.getuid() or not installed.st_mode & 0o111:
        return
    prefix = binary.replace("-", "_") + "-"
    rows = []
    current = []
    for path in deps.glob(prefix + "*"):
        tag = path.name[len(prefix):]
        if not re.fullmatch("[0-9a-f]{16}", tag):
            continue
        status = path.lstat()
        if not stat.S_ISREG(status.st_mode) or status.st_uid != os.getuid() or not status.st_mode & 0o111:
            continue
        identity = _fingerprint(profile, binary, tag)
        if identity is None:
            continue
        if os.path.samestat(installed, status):
            current.append((path, identity))
        elif status.st_nlink == 1 and status.st_mtime_ns < installed.st_mtime_ns:
            rows.append((path, status, identity))
    if len(current) != 1:
        return
    source, current_id = current[0]
    for path, status, identity in rows:
        if identity == current_id:
            yield path, status, top, source, installed


def _test_command(command):
    if not command or Path(command[0]).name != "cargo":
        return False
    args = iter(command[1:])
    for word in args:
        if word in ("--config", "--color", "-Z", "-C"):
            next(args, None)
        elif word.startswith(("--config=", "--color=", "+", "-Z")) or word in (
            "-v", "-vv", "--verbose", "-q", "--quiet", "--offline", "--locked", "--frozen"
        ):
            continue
        else:
            return word == "test"
    return False


def _test_outputs(root):
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    packages = set()
    for member in manifest["workspace"]["members"]:
        crate = root / member / "Cargo.toml"
        if crate.resolve() != crate or not crate.is_relative_to(root):
            continue
        packages.add(tomllib.loads(crate.read_text())["package"]["name"])

    units = {}
    for name in ("debug", "release"):
        profile = root / "target" / name
        deps = profile / "deps"
        index = profile / ".fingerprint"
        if (not index.is_dir() or index.resolve() != index or deps.resolve() != deps
                or any((directory / guard.EVIDENCE_MARKER).exists() for directory in (profile, deps, index))):
            continue
        for directory in index.iterdir():
            package, _, tag = directory.name.rpartition("-")
            if package not in packages or not re.fullmatch("[0-9a-f]{16}", tag):
                continue
            if directory.is_symlink() or not directory.is_dir() or (directory / guard.EVIDENCE_MARKER).exists():
                continue
            fingerprints = list(directory.glob("test-*.json"))
            if len(fingerprints) != 1 or fingerprints[0].is_symlink():
                continue
            fp = fingerprints[0]
            match = re.fullmatch(r"test-(?:lib|bin|integration-test)-([A-Za-z0-9_-]+)", fp.stem)
            if match is None:
                continue
            path = deps / (match[1].replace("-", "_") + "-" + tag)
            try:
                state = path.lstat()
            except FileNotFoundError:
                continue
            if not stat.S_ISREG(state.st_mode) or state.st_uid != os.getuid() or not state.st_mode & 0o111:
                continue
            doc = json.loads(fp.read_text())
            if type(doc.get("target")) is int and type(doc.get("path")) is int:
                identity = (name, package, fp.stem, doc["target"], doc["path"])
                units[path] = (identity, state)
    return units


def test_snapshot(root: Path, command):
    """Record existing test units immediately before shared-target Cargo test."""
    if not _test_command(command):
        return None
    try:
        return _test_outputs(root.resolve())
    except (OSError, ValueError, KeyError, TypeError, AttributeError):
        return None


def _test_candidates(root, before):
    if before is None:
        return
    after = _test_outputs(root)
    rebuilt = {}
    # A timestamp change alone can be caused by touch or cache maintenance.
    for path, (unit, state) in after.items():
        old = before.get(path)
        if old is None or (
            old[0] == unit and
            (state.st_dev, state.st_ino, state.st_size)
            != (old[1].st_dev, old[1].st_ino, old[1].st_size)
        ):
            rebuilt.setdefault(unit, []).append((path, state))
    for path, (unit, previous) in before.items():
        if unit not in rebuilt or path not in after:
            continue
        same_unit, state = after[path]
        if same_unit != unit or metadata.identity(previous) != metadata.identity(state) or state.st_nlink != 1:
            continue
        newer = [(p, s) for p, s in rebuilt[unit] if s.st_mtime_ns > state.st_mtime_ns]
        if newer:
            yield path, state, newer


def _outputs(root, before):
    for name in ("debug", "release"):
        for binary in PRODUCTS:
            for path, state, top, current, installed in _candidates(root / "target" / name, binary):
                yield path, state, [(top, installed), (current, installed)]
    yield from _test_candidates(root, before)


def retire_superseded(root: Path, *, protect=(), tests_before=None) -> dict:
    """Return individual retirements/deferrals. Never sweep a Cargo profile."""
    import manage_cargo_cache as manager

    root = root.resolve()
    target = root / "target"
    result = {"removed": [], "reclaimed_bytes": 0, "deferred": []}
    if target.is_symlink() or (target / guard.EVIDENCE_MARKER).exists():
        return result
    try:
        held = _held_digests(target)
        protected = {(root / p).resolve() for p in protect}
        for path, state, replacements in _outputs(root, tests_before):
            if path in protected:
                continue
            relative = str(path.relative_to(root))
            if manager.active_processes(builds_only=True):
                result["deferred"].append("another Cargo/rustc process is active")
                return result
            tracked = subprocess.run(["git", "ls-files", "-z", "--", relative],
                                     cwd=root, capture_output=True, check=True)
            if tracked.stdout:
                continue
            try:
                with ExitStack() as stack:
                    item = retention.Bound(root, relative, stack, executable=True)
                    if (item.expected["sha256"] in held or item.expected["nlink"] != 1
                            or metadata.identity(state) != metadata.identity(os.fstat(item.fd))
                            or any(metadata.identity(initial) != metadata.identity(new.lstat())
                                   for new, initial in replacements)):
                        continue
                    item.verify(content=False)
                    os.unlink(item.name, dir_fd=item.parent)
                    result["removed"].append(relative)
                    result["reclaimed_bytes"] += state.st_blocks * 512
                    item.accept_unlink(item.post_unlink())
            except (OSError, guard.ResourcePolicyError) as exc:
                # ETXTBSY is expected when an older QA session is running.
                result["deferred"].append(f"{relative}: {exc}")
    except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.SubprocessError) as exc:
        result["deferred"].append(str(exc))
    return result
