#!/usr/bin/env python3
"""Rotate disposable per-task Cargo build trees as a bounded ring.

Cargo never retires superseded build output, and the Datum QA convention gives
every task its own target tree. Without rotation those trees accumulate without
limit until the resource guard refuses every build, which is a worse outcome
than losing a build that nothing needs. A build tree is rebuildable output, not
evidence: the newest `keep` trees survive and older ones are evicted oldest
first, exactly as a recorder overwrites its oldest footage.

Each tree records its own creation and last use in `.datum-build-stamp.json`,
because Cargo rewrites artifact mtimes and a directory timestamp therefore says
nothing about when a task actually used the tree. Legacy trees without a stamp
fall back to the released QA build-info annotation and then to the directory
mtime, so the untracked history still rotates out.

Eviction never overrides an explicit owner hold, a live process, or a tree in
recent use; those are reported as retained rather than silently deleted.
"""

from __future__ import annotations

from dataclasses import dataclass
import datetime as dt
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import subprocess

import run_cargo_guarded as guard

STAMP_NAME = ".datum-build-stamp.json"
#: The established disposable per-task QA namespace.
TASK_GROUPS = ("qa",)
#: Shared trees and evidence that rotation must never consider.
PROTECTED_NAMES = {"debug", "release", "tmp", "test-artifacts", "proofs", "build-archive"}
#: A tree used this recently belongs to work in flight, whatever its rank.
RECENT_USE_HOURS = 24


def _now() -> dt.datetime:
    return dt.datetime.now(dt.timezone.utc)


def _parse(value: object) -> dt.datetime | None:
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        parsed = dt.datetime.fromisoformat(value)
    except ValueError:
        return None
    return parsed if parsed.tzinfo else parsed.replace(tzinfo=dt.timezone.utc)


def _is_cargo_target(path: Path) -> bool:
    if not path.is_dir() or path.is_symlink():
        return False
    return (path / ".rustc_info.json").is_file() or any(
        (path / profile).is_dir() for profile in ("debug", "release")
    )


def rotatable_trees(root: Path) -> list[Path]:
    """Disposable per-task trees, nested task groups included.

    The resource guard counts `target/<group>/<task>` toward the ceiling but the
    cleanup tool only ever recognized depth-one trees, so these were countable
    and unreclaimable at the same time. Both depths rotate here.
    """
    target = root / "target"
    if not target.is_dir():
        return []
    trees: list[Path] = []
    for entry in sorted(target.iterdir()):
        if entry.is_symlink() or not entry.is_dir():
            continue
        if entry.name in PROTECTED_NAMES or (entry / guard.EVIDENCE_MARKER).is_file():
            continue
        if entry.name in TASK_GROUPS:
            trees.extend(
                nested
                for nested in sorted(entry.iterdir())
                if (_is_cargo_target(nested) or (nested / "build-info.json").is_file())
                and not (nested / guard.EVIDENCE_MARKER).is_file()
            )
        elif _is_cargo_target(entry):
            trees.append(entry)
    return trees


def read_stamp(tree: Path) -> dict:
    try:
        document = json.loads((tree / STAMP_NAME).read_text())
    except (OSError, ValueError):
        return {}
    return document if isinstance(document, dict) else {}


def touch_stamp(tree: Path, *, workload: str | None = None, command: str | None = None) -> None:
    """Record first creation and most recent use of a disposable build tree.

    Failure to stamp never fails a build; an unstamped tree simply rotates on
    its weaker fallback ordering.
    """
    try:
        if not tree.is_dir() or tree.is_symlink():
            return
        existing = read_stamp(tree)
        moment = _now().isoformat(timespec="seconds")
        document = {
            "created": existing.get("created") or moment,
            "last_used": moment,
            "uses": int(existing.get("uses", 0)) + 1 if str(existing.get("uses", 0)).isdigit() else 1,
        }
        if workload:
            document["workload"] = workload
        if command:
            document["command"] = command
        temporary = tree / f"{STAMP_NAME}.new"
        temporary.write_text(json.dumps(document, indent=2, sort_keys=True) + "\n")
        temporary.replace(tree / STAMP_NAME)
    except OSError:
        return


def _ordering_time(tree: Path) -> tuple[dt.datetime, str]:
    """Most recent credible use of a tree, with the source of that belief."""
    stamp = read_stamp(tree)
    recorded = _parse(stamp.get("last_used")) or _parse(stamp.get("created"))
    if recorded is not None:
        return recorded, "stamp"
    try:
        info = json.loads((tree / "build-info.json").read_text())
        annotated = _parse(info.get("created")) if isinstance(info, dict) else None
        if annotated is not None:
            return annotated, "build-info"
    except (OSError, ValueError):
        pass
    try:
        return dt.datetime.fromtimestamp(tree.stat().st_mtime, dt.timezone.utc), "mtime"
    except OSError:
        return dt.datetime.fromtimestamp(0, dt.timezone.utc), "missing"


def _owner_hold(tree: Path) -> bool:
    try:
        info = json.loads((tree / "build-info.json").read_text())
    except (OSError, ValueError):
        return False
    retention = info.get("build_retention") if isinstance(info, dict) else None
    return bool(retention.get("owner_hold")) if isinstance(retention, dict) else False


def _is_repository(root: Path) -> bool:
    result = subprocess.run(
        ["git", "-C", str(root), "rev-parse", "--is-inside-work-tree"],
        capture_output=True, check=False, text=True,
    )
    return result.returncode == 0 and result.stdout.strip() == "true"


def _tracked(root: Path, tree: Path) -> bool:
    """Never delete a path version control is responsible for.

    Outside a work tree nothing is tracked, so the absence of a repository is
    not evidence of tracking; inside one, a failed query is unverifiable and
    conservatively counts as tracked.
    """
    if not _is_repository(root):
        return False
    relative = str(tree.relative_to(root))
    result = subprocess.run(
        ["git", "ls-files", "-z", "--", relative], cwd=root, capture_output=True, check=False
    )
    return bool(result.returncode or result.stdout)


@dataclass(frozen=True)
class Candidate:
    tree: Path
    relative: str
    used: dt.datetime
    basis: str
    size: int
    reason: str | None  # None when evictable.


def plan(root: Path, keep: int, *, protect: tuple[Path, ...] = (), now: dt.datetime | None = None) -> list[Candidate]:
    """Rank trees newest-first and classify each as retained or evictable."""
    if keep < 1:
        raise guard.ResourcePolicyError("build-tree rotation must keep at least one tree")
    root = root.resolve()
    moment = now or _now()
    held = {path.resolve() for path in protect}
    ranked = sorted(
        ((tree, *_ordering_time(tree)) for tree in rotatable_trees(root)),
        key=lambda row: row[1],
        reverse=True,
    )
    candidates: list[Candidate] = []
    for rank, (tree, used, basis) in enumerate(ranked):
        reason: str | None = None
        if rank < keep:
            reason = f"within the newest {keep}"
        elif tree.resolve() in held:
            reason = "active build target"
        elif _owner_hold(tree):
            reason = "explicit owner hold"
        elif (moment - used) < dt.timedelta(hours=RECENT_USE_HOURS):
            reason = f"used within {RECENT_USE_HOURS}h"
        elif _tracked(root, tree):
            reason = "tracked or unverifiable path"
        candidates.append(
            Candidate(
                tree=tree,
                relative=str(tree.relative_to(root)),
                used=used,
                basis=basis,
                size=guard._tree_size(tree) if reason is None else 0,
                reason=reason,
            )
        )
    return candidates


def rotate(
    root: Path,
    keep: int,
    active_check,
    users_check,
    *,
    apply: bool = False,
    protect: tuple[Path, ...] = (),
    now: dt.datetime | None = None,
) -> dict:
    """Evict trees beyond the ring. The caller already holds the build lock."""
    candidates = plan(root, keep, protect=protect, now=now)
    evictable = [item for item in candidates if item.reason is None]
    receipt = {
        "operation": "build_tree_rotation",
        "keep": keep,
        "apply": apply,
        "considered": len(candidates),
        "retained": [
            {"path": item.relative, "reason": item.reason, "used": item.used.isoformat(), "basis": item.basis}
            for item in candidates
            if item.reason is not None
        ],
        "selected": [
            {"path": item.relative, "bytes": item.size, "used": item.used.isoformat(), "basis": item.basis}
            for item in evictable
        ],
        "removed": [],
        "reclaimed_bytes": 0,
    }
    if not evictable:
        receipt["status"] = "nothing to rotate"
        return receipt
    if apply:
        active = active_check()
        if active:
            raise guard.ResourcePolicyError(
                "rotation refused while builds are active: " + ", ".join(active)
            )
        users = users_check([item.tree for item in evictable])
        if users:
            raise guard.ResourcePolicyError(
                "rotation refused for active build executables: " + ", ".join(users)
            )
        for item in evictable:
            if PurePosixPath(item.relative).parts[0] != "target":
                raise guard.ResourcePolicyError(f"refusing eviction outside target/: {item.relative}")
            shutil.rmtree(item.tree)
            receipt["removed"].append(item.relative)
            receipt["reclaimed_bytes"] += item.size
    receipt["status"] = "rotated" if apply else "dry run"
    return receipt


def describe(receipt: dict) -> str:
    lines = [
        f"Build-tree rotation ({receipt['status']}): keep newest {receipt['keep']}; "
        f"{receipt['considered']} disposable trees considered"
    ]
    verb = "Removed" if receipt["apply"] else "Would remove"
    for item in receipt["selected"]:
        lines.append(f"  {verb} {item['path']}  {guard.format_gib(item['bytes'])}  (last used {item['used']} by {item['basis']})")
    if receipt["selected"]:
        total = sum(item["bytes"] for item in receipt["selected"])
        lines.append(f"  {'Reclaimed' if receipt['apply'] else 'Would reclaim'} {guard.format_gib(total)}")
    for item in receipt["retained"]:
        lines.append(f"  Retained {item['path']}  ({item['reason']})")
    opaque = receipt.get("uninspectable_processes") or []
    if opaque:
        lines.append(f"  {len(opaque)} process executables uninspectable; no process-idle assertion for them")
    return "\n".join(lines)


#: Private runnable-copy namespaces. Build output is rotated here; the
#: manifests, logs and captures beside it are evidence and are never touched.
COPY_GROUPS = (".datum/scratch/codex-delivery", ".datum/scratch/schematic-interaction-qa")


@dataclass(frozen=True)
class CopySet:
    bundle: Path
    relative: str
    used: dt.datetime
    binaries: tuple[Path, ...]
    size: int
    reason: str | None


def _bundle_binaries(bundle: Path) -> tuple[tuple[Path, ...], dt.datetime]:
    binaries, newest = [], dt.datetime.fromtimestamp(0, dt.timezone.utc)
    try:
        entries = sorted(bundle.iterdir())
    except OSError:
        return (), newest
    for entry in entries:
        if not entry.is_file() or entry.is_symlink():
            continue
        try:
            status = entry.stat()
        except OSError:
            continue
        if status.st_mode & 0o111:
            binaries.append(entry)
            newest = max(newest, dt.datetime.fromtimestamp(status.st_mtime, dt.timezone.utc))
    return tuple(binaries), newest


def plan_copies(root: Path, keep: int, *, now: dt.datetime | None = None) -> list[CopySet]:
    """Rank runnable-copy bundles newest-first within each private namespace.

    The ring is per namespace because these are independent QA lanes; a lane
    that has not built for weeks must not keep another lane's current binaries
    alive, nor be evicted by it.
    """
    if keep < 1:
        raise guard.ResourcePolicyError("runnable-copy rotation must keep at least one bundle")
    root = root.resolve()
    moment = now or _now()
    plans: list[CopySet] = []
    for group in COPY_GROUPS:
        directory = root / group
        if not directory.is_dir() or directory.is_symlink():
            continue
        found = []
        for bundle in sorted(directory.iterdir()):
            if not bundle.is_dir() or bundle.is_symlink():
                continue
            binaries, used = _bundle_binaries(bundle)
            if binaries:
                found.append((bundle, binaries, used))
        found.sort(key=lambda row: row[2], reverse=True)
        for rank, (bundle, binaries, used) in enumerate(found):
            reason: str | None = None
            if rank < keep:
                reason = f"within the newest {keep} in {group}"
            elif (moment - used) < dt.timedelta(hours=RECENT_USE_HOURS):
                reason = f"built within {RECENT_USE_HOURS}h"
            elif _tracked(root, bundle):
                reason = "tracked or unverifiable path"
            plans.append(
                CopySet(
                    bundle=bundle,
                    relative=str(bundle.relative_to(root)),
                    used=used,
                    binaries=binaries,
                    size=sum(binary.stat().st_size for binary in binaries) if reason is None else 0,
                    reason=reason,
                )
            )
    return plans


def rotate_copies(root: Path, keep: int, active_check, users_check, *,
                  apply: bool = False, now: dt.datetime | None = None) -> dict:
    """Retire superseded private runnable copies, preserving all evidence."""
    plans = plan_copies(root, keep, now=now)
    evictable = [item for item in plans if item.reason is None]
    receipt = {
        "operation": "runnable_copy_rotation",
        "keep": keep,
        "apply": apply,
        "considered": len(plans),
        "retained": [
            {"path": item.relative, "reason": item.reason, "used": item.used.isoformat(), "basis": "binary mtime"}
            for item in plans if item.reason is not None
        ],
        "selected": [
            {"path": item.relative, "bytes": item.size, "used": item.used.isoformat(),
             "binaries": [binary.name for binary in item.binaries], "basis": "binary mtime"}
            for item in evictable
        ],
        "removed": [], "reclaimed_bytes": 0,
    }
    if not evictable:
        receipt["status"] = "nothing to rotate"
        return receipt
    if apply:
        active = active_check()
        if active:
            raise guard.ResourcePolicyError(
                "rotation refused while builds are active: " + ", ".join(active))
        users = users_check([binary for item in evictable for binary in item.binaries])
        if users:
            raise guard.ResourcePolicyError(
                "rotation refused for active build executables: " + ", ".join(users))
        for item in evictable:
            # Only the executable copies go. Manifests, hashes, depfiles,
            # logs and captures in the same bundle are evidence and remain.
            for binary in item.binaries:
                reclaimed = binary.stat().st_size
                binary.unlink()
                receipt["reclaimed_bytes"] += reclaimed
            receipt["removed"].append(item.relative)
    receipt["status"] = "rotated" if apply else "dry run"
    return receipt
