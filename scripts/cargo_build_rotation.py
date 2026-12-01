#!/usr/bin/env python3
"""Rotate disposable per-task Cargo build trees as a bounded ring.

The guard records creation and last use in .datum-build-stamp.json. Only a
guard-created disposable target with an exclusively compiler-owned layout
can rotate. Older targets without this ownership remain available for review.

Eviction never overrides an explicit owner hold, a live process, or a tree in
recent use; those are reported as retained rather than silently deleted.
"""

from __future__ import annotations

from dataclasses import dataclass
import datetime as dt
import json
import os
import re
import stat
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


def touch_stamp(tree: Path, *, workload: str | None = None, command: str | None = None,
                created_for_build: bool = False) -> None:
    """Record first creation and most recent use of a disposable build tree.

    Failure to stamp leaves ownership unknown and retains the tree.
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
        if created_for_build or existing.get("disposable") is True:
            document["disposable"] = True
        if workload:
            document["workload"] = workload
        if command:
            document["command"] = command
        temporary = tree / f"{STAMP_NAME}.new"
        with temporary.open("x") as output:
            json.dump(document, output, indent=2, sort_keys=True)
            output.write("\n")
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


def _managed_path(root: Path, path: Path) -> bool:
    target = root / "target"
    return (path.parent == target and path.name not in PROTECTED_NAMES | set(TASK_GROUPS)
            or path.parent.parent == target and path.parent.name in TASK_GROUPS)


def _held_tree(tree: Path) -> str | None:
    if (tree / "build-info.json").exists() or (tree / "build-info.json").is_symlink():
        # The QA lifecycle retires exactly the registered binaries and keeps its receipt.
        return "registered QA build or owner hold"
    if read_stamp(tree).get("disposable") is not True:
        return "no disposable-target ownership"
    return None


def ring_exceeded(root: Path, keep: int, target_dir: Path) -> bool:
    """Cheap count before scanning old, owned trees for retirement."""
    trees = {tree for tree in rotatable_trees(root) if _held_tree(tree) is None}
    if _managed_path(root, target_dir) and not target_dir.exists():
        trees.add(target_dir)
    return len(trees) > keep


# Only remove files belonging to the compiler's layout inside a managed tree.
# Build scripts can persist arbitrary outputs; ambiguous files retain the tree.
_FINGERPRINT = re.compile(
    r"(?:dep-|output-)?(?:run-build-script|build-script|lib|bin|test-lib|test-bin|example|test|bench)"
    r"-[\w-]+(?:\.json)?"
)
_PACKAGE_DIR = re.compile(r"[\w.-]+-[0-9a-f]{16}")
_CRATE_FILE = re.compile(r"[\w.-]+-[0-9a-f]{16}(?:\.[\w.]+)?")


def _compiler_file(tree: Path, path: Path) -> bool:
    parts = path.relative_to(tree).parts
    if len(parts) == 1:
        return path.name in {STAMP_NAME, ".rustc_info.json", "CACHEDIR.TAG"}
    if parts[0] not in {"debug", "release"}:
        return False
    name = path.name
    if len(parts) == 2:
        if name in {".cargo-lock", ".cargo-artifact-lock", ".cargo-build-lock"}:
            return path.stat().st_size == 0
        if path.suffix == ".d":
            return path.with_suffix("").is_file()
        return path.with_name(name + ".d").is_file() and _compiler_bytes(path)
    if len(parts) == 4 and parts[1] == ".fingerprint" and _PACKAGE_DIR.fullmatch(parts[2]):
        return name == "invoked.timestamp" or bool(_FINGERPRINT.fullmatch(name))
    if len(parts) == 3 and parts[1] in {"deps", "examples"} and _CRATE_FILE.fullmatch(name):
        return path.suffix == ".d" or _compiler_bytes(path)
    if len(parts) == 4 and parts[1] == "build" and _PACKAGE_DIR.fullmatch(parts[2]):
        if name in {"invoked.timestamp", "root-output", "output", "stderr"}:
            return True
        if name == "build-script-build" or re.fullmatch("build_script_build-[0-9a-f]{16}", name):
            return _compiler_bytes(path)
        return bool(re.fullmatch(r"build_script_build-[0-9a-f]{16}\.d", name))
    if len(parts) >= 4 and parts[1] == "incremental":
        import cargo_cache_metadata as metadata

        relative = parts[2:]
        if (not metadata.CRATE.fullmatch(relative[0])
                or not (len(relative) == 2 and metadata.LOCK.fullmatch(name)
                        or len(relative) == 3 and metadata.SESSION.fullmatch(relative[1]))):
            return False
        parent = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
        try:
            metadata.MetadataTree._file(parent, name, "/".join(relative))
        except guard.ResourcePolicyError:
            return False
        finally:
            os.close(parent)
        return True
    if len(parts) == 5 and parts[1] == "build" and parts[3] == "out" and _PACKAGE_DIR.fullmatch(parts[2]):
        return _generated_output(path)
    return False


def _generated_output(path: Path) -> bool:
    directory = path.parent
    anchor = directory.parent / "root-output"
    if anchor.is_symlink() or not anchor.is_file() or anchor.read_bytes().strip() != os.fsencode(directory):
        return False
    if path.suffix in {".a", ".o", ".bc", ".rlib", ".rmeta", ".so"}:
        return _compiler_bytes(path)
    profile = directory.parents[2]
    target = os.fsencode(path) + b":"
    if path.suffix not in {".rs", ".bin"}:
        return False
    # The rustc depfile must name this exact generated input. Never infer a
    # payload's origin from its extension or proximity to a held build alone.
    crate = directory.parent.name.rsplit("-", 1)[0].replace("-", "_")
    for depfile in (profile / "deps").glob(crate + "-*.d"):
        if depfile.is_symlink() or not depfile.is_file():
            continue
        with depfile.open("rb") as src:
            if any(line.rstrip(b"\r\n") == target for line in src):
                if path.suffix == ".rs":
                    # Generated source is plain text. A binary DB with a Rust
                    # filename cannot qualify even when referenced by rustc.
                    return b"\x00" not in path.read_bytes()
                return _source_table(path)
    return False


def _source_table(path: Path) -> bool:
    # These build.rs outputs embed length-prefixed Rust sources for migration.
    if (not path.parent.parent.name.startswith("eda-engine-")
            or path.name not in {"footprint_sources.bin", "sealing_sources.bin"}):
        return False
    remaining = path.stat().st_size
    if not remaining:
        return False
    with path.open("rb") as src:
        while remaining:
            header = src.read(8)
            length = int.from_bytes(header, "big")
            if len(header) != 8 or not 0 < length <= min(4096, remaining - 16):
                return False
            name = src.read(length)
            size = int.from_bytes(src.read(8), "big")
            remaining -= length + 16
            if not name.startswith(b"src/") or not name.endswith(b".rs") or size > remaining:
                return False
            src.seek(size, os.SEEK_CUR)
            remaining -= size
    return True


def _compiler_bytes(path: Path) -> bool:
    with path.open("rb") as f:
        head = f.read(8)
    return (
        (path.suffix in {"", ".so", ".o"} and head.startswith(b"\x7fELF"))
        or (path.suffix in {".rlib", ".a"} and head in {b"!<arch>\n", b"!<thin>\n"})
        or (path.suffix == ".rmeta" and head.startswith(b"rust"))
        or (path.suffix in {".o", ".bc"} and head.startswith(b"BC\xc0\xde"))
    )


def _pure_compiler_tree(tree: Path) -> bool:
    def fail(error):
        raise error
    device = tree.stat().st_dev
    for base, dirs, files in os.walk(tree, onerror=fail):
        for name in dirs:
            path = Path(base) / name
            if path.is_symlink() or path.stat().st_dev != device:
                return False
        for name in files:
            path = Path(base) / name
            info = path.lstat()
            if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or not _compiler_file(tree, path):
                return False
    return True


def active_tree_users(paths: list[Path]) -> list[str]:
    """Whole-tree deletion requires complete process visibility."""
    import manage_cargo_cache as cache

    try:
        users = cache.active_cache_users(paths, Path("/proc"), include_mappings=True)
        for process in Path("/proc").iterdir():
            if not process.name.isdigit():
                continue
            try:
                if process.stat().st_uid != os.getuid():
                    continue
                for ref in [process / "cwd", *(process / "fd").iterdir()]:
                    try:
                        opened = ref.readlink()
                    except FileNotFoundError:
                        continue
                    if any(opened.is_relative_to(p) for p in paths):
                        users.append(f"{process.name} ({opened})")
            except FileNotFoundError:
                continue
        return users
    except PermissionError as error:
        raise guard.ResourcePolicyError(f"cannot inspect active build-tree users: {error}") from error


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
    # The current dedicated target consumes one slot even before mkdir/stamping.
    incoming = {p for p in held if _managed_path(root, p) and not p.exists()}
    owned = [tree for tree, _, _ in ranked if _held_tree(tree) is None]
    current = {tree for tree in owned if any(p.is_relative_to(tree) for p in held)}
    spare = max(0, keep - len(incoming) - len(current))
    newest = set([tree for tree in owned if tree not in current][:spare])
    candidates: list[Candidate] = []
    for tree, used, basis in ranked:
        reason: str | None = None
        if any(p.is_relative_to(tree) for p in held):
            reason = "active build target"
        elif held_reason := _held_tree(tree):
            reason = held_reason
        elif tree in newest:
            reason = f"within the newest {keep}"
        elif (moment - used) < dt.timedelta(hours=RECENT_USE_HOURS):
            reason = f"used within {RECENT_USE_HOURS}h"
        elif _tracked(root, tree):
            reason = "tracked or unverifiable path"
        elif not _pure_compiler_tree(tree):
            reason = "mixed or unrecognized output"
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
        for item in reversed(evictable):
            if PurePosixPath(item.relative).parts[0] != "target":
                raise guard.ResourcePolicyError(f"refusing eviction outside target/: {item.relative}")
            if (item.tree.resolve() != item.tree or _held_tree(item.tree)
                    or (item.tree / guard.EVIDENCE_MARKER).exists()
                    or _tracked(root, item.tree) or not _pure_compiler_tree(item.tree)):
                raise guard.ResourcePolicyError(f"rotation ownership or contents changed: {item.relative}")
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
