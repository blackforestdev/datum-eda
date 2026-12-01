#!/usr/bin/env python3
"""Run Cargo under Datum's cross-session resource and serialization policy."""

from __future__ import annotations

import argparse
import fcntl
import os
import re
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import time
import tomllib
from contextlib import contextmanager
from dataclasses import dataclass
from typing import Iterator, Sequence


import cargo_retention_watch
from cargo_host_policy import (DEFAULT_POLICY, GIB, LOCAL_POLICY_NAME, ROOT, ResourcePolicy,
                               ResourcePolicyError, load_policy, registered_worktrees)

ACTIVE_GUARD = "DATUM_CARGO_GUARD_ACTIVE"
#: A tree whose root carries this file is declared mission evidence: excluded
#: from cache accounting, protected from rotation and cache removal. Honored
#: only outside the shared profile caches (PRODUCT_MECHANICS_070).
EVIDENCE_MARKER = ".datum-retained-evidence.json"


@dataclass(frozen=True)
class ResourceSnapshot:
    target_dir: Path
    target_bytes: int
    target_filesystem_free_bytes: int
    tmp_free_bytes: int
    retained_cache_bytes: int = 0
    available_memory_bytes: int = 0


def available_memory_bytes() -> int:
    """MemAvailable from the kernel: reclaim-aware, the admission authority."""
    try:
        for line in Path("/proc/meminfo").read_text().splitlines():
            if line.startswith("MemAvailable:"):
                return int(line.split()[1]) * 1024
    except (OSError, ValueError, IndexError):
        pass
    return 0


_VANISHED_LINE = re.compile(r"^du: cannot access '[^\n]*': No such file or directory$")


def _du_output(arguments: Sequence[str]) -> str:
    """Run du for advisory size accounting, tolerating only vanished paths.

    The scan can race with a live build or QA run deleting files; du then
    exits nonzero complaining about paths that no longer exist while still
    totalling what it saw. Only that failure shape is accepted. Any other
    stderr content or a nonzero exit without it (permissions, I/O errors)
    still raises, and the hard free-space and workspace-protection checks do
    not go through this path at all.
    """
    completed = subprocess.run(list(arguments), capture_output=True, text=True)
    stderr_lines = [line for line in completed.stderr.splitlines() if line]
    only_vanished = bool(stderr_lines) and all(
        _VANISHED_LINE.fullmatch(line) for line in stderr_lines
    )
    if (completed.returncode != 0 or stderr_lines) and not only_vanished:
        raise subprocess.CalledProcessError(
            completed.returncode or 1, list(arguments), completed.stdout, completed.stderr
        )
    return completed.stdout


def _tree_size(path: Path) -> int:
    if not path.exists():
        return 0
    output = _du_output(["du", "-sx", "--block-size=1", str(path)])
    if not output.strip():
        return 0
    return int(output.split()[0])


def snapshot_resources(target_dir: Path) -> ResourceSnapshot:
    target_probe = target_dir if target_dir.exists() else target_dir.parent
    while not target_probe.exists() and target_probe != target_probe.parent:
        target_probe = target_probe.parent
    return ResourceSnapshot(
        target_dir=target_dir.resolve(),
        target_bytes=build_output_size([target_dir]),
        target_filesystem_free_bytes=shutil.disk_usage(target_probe).free,
        tmp_free_bytes=shutil.disk_usage("/tmp").free,
        retained_cache_bytes=retained_cache_size(ROOT, target_dir),
        available_memory_bytes=available_memory_bytes(),
    )


def _runnable_copies(archive: Path) -> list[Path]:
    if not archive.exists():
        return []
    if archive.is_symlink():
        raise ResourcePolicyError(f"runnable-copy root is a symlink: {archive}")
    result = []
    def walk_error(error):
        if isinstance(error, FileNotFoundError):
            return  # a directory vanished mid-scan; advisory accounting skips it
        raise error
    for parent, directories, files in os.walk(archive, followlinks=False, onerror=walk_error):
        directories[:] = [name for name in directories
                          if not (Path(parent) == archive and re.fullmatch(r"run(?:[0-9]+|[a-z0-9]+[0-9]{8}[a-z]?)", name))
                          and not (Path(parent) / name).is_symlink()]
        for name in files:
            path = Path(parent) / name
            try:
                metadata = path.lstat()
            except FileNotFoundError:
                continue  # vanished between listing and stat
            if not stat.S_ISREG(metadata.st_mode) or not metadata.st_mode & 0o111:
                continue
            try:
                with path.open("rb") as source:
                    header = source.read(18)
            except FileNotFoundError:
                continue  # vanished between stat and open
            if (len(header) == 18 and header[:4] == b"\x7fELF" and header[5] in (1, 2)
                    and int.from_bytes(header[16:18], "little" if header[5] == 1 else "big") in (2, 3)):
                result.append(path)
    return result


def retained_cache_paths(root: Path, target_dir: Path, *, legacy_state: Path | None = None) -> list[Path]:
    """Count shared, alternate and archived build trees without double-counting."""
    candidates = [target_dir]
    roots = registered_worktrees(root) if (root / ".git").exists() or root == ROOT else [root]
    for worktree in roots:
        target = worktree / "target"
        if target.is_symlink() or target.exists() and not target.is_dir():
            raise ResourcePolicyError(f"registered worktree target has unknown type: {target}")
        candidates.append(target)
        candidates.extend((worktree / ".datum").glob("agent-cargo-archive-*"))
        for namespace in ("scratch/codex-delivery", "scratch/schematic-interaction-qa", "workspaces"):
            candidates.extend(_runnable_copies(worktree / ".datum" / namespace))
    # This is the established legacy Datum QA namespace, not a home-directory
    # search. Other roots used by hermetic callers do not inspect the real HOME.
    if legacy_state is None and root.resolve() == ROOT.resolve():
        legacy_state = Path.home() / ".local/state"
    if legacy_state is not None:
        for archive in legacy_state.glob("datum-qa-*"):
            candidates.extend(_runnable_copies(archive))
    paths: list[Path] = []
    for path in sorted({p.resolve() for p in candidates}, key=lambda p: len(p.parts)):
        if not any(path == parent or parent in path.parents for parent in paths):
            paths.append(path)
    return paths


def build_output_paths(path: Path) -> list[Path]:
    """Select compiler trees/artifacts, excluding adjacent persistent QA data.

    Cargo profiles own their complete compiler cache. Outside those profiles,
    historical fixture collections can mix executables with SQLite and proof
    receipts: charge their compiled artifacts, not the whole collection.
    This is accounting only; it grants no authority to delete selected paths.
    """
    if not path.exists():
        return []
    if path.is_symlink():
        raise ResourcePolicyError(f"build-output root is a symlink: {path}")
    if path.is_file():
        return [path]
    result: list[Path] = []
    compiler_archive = path.name.startswith("agent-cargo-archive-")

    def walk_error(error):
        if not isinstance(error, FileNotFoundError):
            raise error

    for parent, directories, files in os.walk(path, followlinks=False, onerror=walk_error):
        base = Path(parent)
        if (EVIDENCE_MARKER in files and base != path
                and base.name not in {"debug", "release"}):
            # Declared mission evidence is not rebuildable cache. The marker is
            # never honored on a walk root (an active build target is charged)
            # or inside the shared profile caches.
            directories[:] = []
            continue
        if (base.name in {"debug", "release"}
                or {"deps", ".fingerprint"} <= set(directories)
                or compiler_archive and base.name in {"incremental", "deps", ".fingerprint", "build"}):
            result.append(base)
            directories[:] = []
            continue
        directories[:] = [name for name in directories if not (base / name).is_symlink()]
        for name in files:
            entry = base / name
            if entry.is_symlink():
                continue
            try:
                if not entry.is_file():
                    continue
                if entry.suffix in {".rlib", ".rmeta", ".o", ".a", ".so", ".bc", ".d"}:
                    result.append(entry)
                else:
                    with entry.open("rb") as source:
                        header = source.read(8)
                    if header.startswith(b"\x7fELF") or header == b"!<arch>\n":
                        result.append(entry)
            except FileNotFoundError:
                continue
    return result


def build_output_size(roots: Sequence[Path]) -> int:
    paths = [selected for root in roots for selected in build_output_paths(root)]
    if not paths:
        return 0
    # One du invocation deduplicates hardlinks across targets and private copies.
    output = _du_output(["du", "-scx", "--block-size=1", "--", *(str(path) for path in paths)])
    lines = output.splitlines()
    if not lines:
        return 0
    return int(lines[-1].split()[0])


def retained_cache_size(root: Path, target_dir: Path, *, legacy_state: Path | None = None) -> int:
    return build_output_size(retained_cache_paths(root, target_dir, legacy_state=legacy_state))


def _is_within(path: Path, parent: Path) -> bool:
    try:
        path.resolve().relative_to(parent.resolve())
    except ValueError:
        return False
    return True


def evaluate_resources(
    policy: ResourcePolicy, snapshot: ResourceSnapshot, workload: str
) -> list[str]:
    # Owner 2026-11-26 supersedes the earlier advisory-only disposition:
    # a remaining overage after safe rotation refuses the next build.
    errors: list[str] = []
    cache_bytes = max(snapshot.target_bytes, snapshot.retained_cache_bytes)
    if (policy.target_high_watermark_bytes is not None
            and cache_bytes > policy.target_high_watermark_bytes):
        errors.append(
            "retained Cargo build output exceeds hard ceiling: "
            f"{format_gib(cache_bytes)} retained; "
            f"limit {format_gib(policy.target_high_watermark_bytes)} "
            f"(machine-local override {LOCAL_POLICY_NAME}); "
            "retire owned obsolete output at an idle boundary with "
            "python3 scripts/manage_cargo_cache.py before retrying; "
            "protected artifacts are not automatically deleted"
        )
    if snapshot.available_memory_bytes < policy.minimum_available_memory_bytes:
        errors.append(
            "insufficient available memory for a build workload: "
            f"{format_gib(snapshot.available_memory_bytes)} available; "
            f"requires {format_gib(policy.minimum_available_memory_bytes)}; "
            "wait for an idle moment or stop memory-heavy processes; "
            "the Cargo cache is not the cause and purging it will not help"
        )
    if workload == "proof" and policy.forbid_tmp_target:
        if _is_within(snapshot.target_dir, Path("/tmp")):
            errors.append(
                f"proof Cargo target must not reside on /tmp: {snapshot.target_dir}"
            )
    if snapshot.tmp_free_bytes < policy.minimum_tmp_free_bytes:
        errors.append(
            "insufficient /tmp reserve: "
            f"{format_gib(snapshot.tmp_free_bytes)} free; "
            f"requires {format_gib(policy.minimum_tmp_free_bytes)}"
        )
    if (
        snapshot.target_filesystem_free_bytes
        < policy.minimum_target_filesystem_free_bytes
    ):
        errors.append(
            "insufficient target-filesystem reserve: "
            f"{format_gib(snapshot.target_filesystem_free_bytes)} free; "
            f"requires {format_gib(policy.minimum_target_filesystem_free_bytes)}"
        )
    return errors


def resource_warnings(
    policy: ResourcePolicy, snapshot: ResourceSnapshot
) -> list[str]:
    cache_bytes = max(snapshot.target_bytes, snapshot.retained_cache_bytes)
    if cache_bytes <= policy.target_soft_limit_bytes:
        return []
    if (policy.target_high_watermark_bytes is not None
            and cache_bytes > policy.target_high_watermark_bytes):
        return [
            "retained Cargo build output exceeds the high watermark: "
            f"{format_gib(cache_bytes)} retained; "
            f"watermark {format_gib(policy.target_high_watermark_bytes)}; "
            "safe rotation will be attempted; a remaining overage refuses "
            "the build; inspect with python3 scripts/manage_cargo_cache.py"
        ]
    return [
        "retained Cargo caches exceed soft target: "
        f"{format_gib(cache_bytes)} used; "
        f"target {format_gib(policy.target_soft_limit_bytes)}; "
        "inspect with python3 scripts/manage_cargo_cache.py"
    ]


def format_gib(byte_count: int) -> str:
    return f"{byte_count / GIB:.1f} GiB"


def running_cache_size(policy: ResourcePolicy, target_dir: Path) -> int:
    used = retained_cache_size(ROOT, target_dir)
    for path, reserve in [(target_dir, policy.minimum_target_filesystem_free_bytes),
                          (Path("/tmp"), policy.minimum_tmp_free_bytes)]:
        available = shutil.disk_usage(path).free
        if available < reserve:
            raise ResourcePolicyError(
                f"filesystem reserve crossed during Cargo execution: {path} has "
                f"{format_gib(available)} free; requires {format_gib(reserve)}"
            )
    return used


def memory_scope_command(
    policy: ResourcePolicy, snapshot: ResourceSnapshot
) -> tuple[list[str], int | None]:
    """A transient-cgroup prefix bounding the build to the machine's spare memory.

    The budget derives from MemAvailable at launch minus the system reserve,
    never below the admission floor. Exhaustion then kills only the build's
    scope with an attributable message instead of letting the kernel OOM
    killer pick an arbitrary victim mid-compile. Without a usable user
    manager the guard falls back to admission-only and says so.
    """
    if not policy.memory_containment or shutil.which("systemd-run") is None:
        return [], None
    probe = subprocess.run(
        ["systemd-run", "--user", "--scope", "--quiet", "--collect", "true"],
        capture_output=True,
    )
    if probe.returncode != 0:
        return [], None
    budget = max(
        snapshot.available_memory_bytes - policy.memory_scope_reserve_bytes,
        policy.minimum_available_memory_bytes,
    )
    return (
        ["systemd-run", "--user", "--scope", "--quiet", "--collect",
         f"--property=MemoryMax={budget}"],
        budget,
    )


def command_environment(
    base: dict[str, str], workload: str, target_dir: Path, policy: ResourcePolicy,
    *, build_dir: Path | None = None,
) -> dict[str, str]:
    environment = dict(base)
    environment[ACTIVE_GUARD] = str(os.getpid())
    environment["CARGO_TARGET_DIR"] = str(target_dir)
    environment["CARGO_BUILD_TARGET_DIR"] = str(target_dir)
    environment["CARGO_BUILD_BUILD_DIR"] = str(build_dir if build_dir is not None else target_dir)
    if workload == "proof":
        environment["CARGO_INCREMENTAL"] = "1" if policy.proof_incremental else "0"
    return environment


@contextmanager
def acquire_lock(lock_path: Path, timeout_seconds: float) -> Iterator[None]:
    lock_path.parent.mkdir(parents=True, exist_ok=True)
    with lock_path.open("a+", encoding="utf-8") as lock_file:
        deadline = time.monotonic() + timeout_seconds
        while True:
            try:
                fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except BlockingIOError:
                if time.monotonic() >= deadline:
                    raise ResourcePolicyError(
                        f"timed out waiting for Cargo resource lock {lock_path}"
                    )
                time.sleep(min(0.25, max(0.0, deadline - time.monotonic())))
        try:
            yield
        finally:
            fcntl.flock(lock_file.fileno(), fcntl.LOCK_UN)


def _directory(value: str, base: Path) -> Path:
    if not isinstance(value, str) or not value:
        raise ResourcePolicyError("Cargo output directory must be a nonempty path")
    try:
        path = Path(value)
        return (path if path.is_absolute() else base / path).resolve()
    except (OSError, ValueError, RuntimeError):
        raise ResourcePolicyError("cannot resolve Cargo output directory") from None


def _target_from_arguments(explicit: str | None) -> Path:
    configured = (explicit or os.environ.get("CARGO_TARGET_DIR")
                  or os.environ.get("CARGO_BUILD_TARGET_DIR"))
    return _directory(configured, Path.cwd()) if configured else (ROOT / "target").resolve()


def _document_targets(document: dict, base: Path) -> dict:
    build = document.get("build", {})
    if not isinstance(build, dict):
        raise ResourcePolicyError("Cargo build configuration must be a table")
    return {name: (build[name], base) for name in ("target-dir", "build-dir") if name in build}


def _included_targets(document: dict, directory: Path, active: tuple[Path, ...]) -> dict:
    includes = document.get("include", [])
    if not isinstance(includes, list):
        raise ResourcePolicyError("Cargo configuration includes must be an array")
    targets = {}
    for entry in includes:
        optional = False
        if isinstance(entry, dict):
            optional = entry.get("optional", False)
            entry = entry.get("path")
        if not isinstance(entry, str) or not isinstance(optional, bool):
            raise ResourcePolicyError("invalid Cargo configuration include")
        path = directory / entry
        if path.suffix != ".toml":
            raise ResourcePolicyError("Cargo configuration includes must name TOML files")
        targets.update(_file_targets(path, active, optional=optional))
    return targets


def _file_targets(path: Path, active: tuple[Path, ...] = (), *, optional: bool = False) -> dict:
    # Cargo resolves include names beside the including file, but output paths
    # two levels above the file, including files explicitly passed via --config.
    try:
        identity = path.resolve()
    except (OSError, ValueError, RuntimeError):
        raise ResourcePolicyError("cannot resolve Cargo configuration file") from None
    if identity in active or len(active) >= 32:
        raise ResourcePolicyError("cyclic or excessively nested Cargo configuration includes")
    try:
        with path.open("rb") as source:
            document = tomllib.load(source)
    except FileNotFoundError:
        if optional:
            return {}
        raise ResourcePolicyError("Cargo configuration file is missing") from None
    except (OSError, ValueError):
        raise ResourcePolicyError("cannot read valid Cargo TOML configuration") from None
    targets = _included_targets(document, path.parent, (*active, identity))
    targets.update(_document_targets(document, path.parent.parent))
    return targets


def _config_targets(value: str, cwd: Path) -> dict:
    if "=" not in value:
        path = Path(value)
        return _file_targets(path if path.is_absolute() else cwd / path)
    try:
        document = tomllib.loads(value)
    except ValueError:
        raise ResourcePolicyError("invalid inline Cargo TOML configuration") from None
    targets = _included_targets(document, cwd, ())
    targets.update(_document_targets(document, cwd))
    return targets


def refuse_evidence_output(path: Path, target_root: Path) -> None:
    if any((p / EVIDENCE_MARKER).exists() for p in (path, *path.parents)
           if p.is_relative_to(target_root)):
        raise ResourcePolicyError("Cargo output cannot use a retained evidence directory")


def validate_output_directories(command: Sequence[str], target: Path) -> Path:
    """Bind explicit Cargo overrides before resource inspection or child launch.

    The guard is not a sandbox for aliases/plugins or arbitrary subprocesses.
    Canonical environment paths override ordinary discovered configuration;
    explicit --config values override that environment and need validation here.
    """
    target_root = ROOT.resolve() / "target"
    if not target.is_relative_to(target_root):
        raise ResourcePolicyError("Cargo output must remain inside the repository target directory")
    refuse_evidence_output(target, target_root)
    cwd = Path.cwd()
    targets = {}
    direct = None
    index = 1
    while index < len(command):
        argument = command[index]
        if argument == "--":
            break  # Everything remaining belongs to the test/program/compiler.
        if argument == "-C" or argument.startswith("-C"):
            raise ResourcePolicyError("Cargo -C is unsupported; run the guard from the desired directory")
        option, separator, value = argument.partition("=")
        if option in {"--target-dir", "--config"}:
            if not separator:
                index += 1
                if index >= len(command) or command[index] == "--":
                    raise ResourcePolicyError("Cargo target/config option requires a value")
                value = command[index]
            if option == "--target-dir":
                direct = (value, cwd)
            else:
                targets.update(_config_targets(value, cwd))
        index += 1
    effective = direct if direct is not None else targets.get("target-dir")
    if effective is not None and _directory(*effective) != target:
        raise ResourcePolicyError("Cargo target override differs from guarded target; use the same --target-dir")
    build = targets.get("build-dir")
    if build is None and os.environ.get("CARGO_BUILD_BUILD_DIR"):
        build = (os.environ["CARGO_BUILD_BUILD_DIR"], cwd)
    if build is not None:
        if not isinstance(build[0], str) or "{" in build[0] or "}" in build[0]:
            raise ResourcePolicyError("Cargo build-dir needs a concrete guarded path; expand templates explicitly")
        build_dir = _directory(*build)
        if not build_dir.is_relative_to(target):
            raise ResourcePolicyError("Cargo build-dir escapes guarded target; use a concrete directory inside it")
        refuse_evidence_output(build_dir, target_root)
        return build_dir
    return target


def _parse_args(argv: Sequence[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workload", choices=("interactive", "proof"), required=True)
    parser.add_argument("--target-dir")
    parser.add_argument("--policy", type=Path, default=DEFAULT_POLICY)
    parser.add_argument("--check-only", action="store_true")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args(argv)
    if args.command and args.command[0] == "--":
        args.command = args.command[1:]
    if not args.check_only:
        if not args.command or Path(args.command[0]).name != "cargo":
            parser.error("the guarded command must begin with cargo")
    return args


def refuse_native_projects(target: Path) -> None:
    """Cargo cleanup must never own persistent native fixture/user inputs."""
    if target.exists():
        marker = next(target.rglob("project.json"), None)
        if marker is not None:
            raise ResourcePolicyError(
                f"native project found in disposable Cargo output: {marker}; "
                "preserve/migrate it with scripts/relocate_target_workspaces.py first"
            )


def rotate_for_headroom(policy: ResourcePolicy, target_dir: Path) -> str | None:
    """Rotate eligible disposable targets while holding the build lock."""
    import cargo_build_rotation as rotation
    import manage_cargo_cache as manager

    receipt = rotation.rotate(
        ROOT, policy.task_target_retention,
        lambda: manager.active_processes(builds_only=True),
        rotation.active_tree_users, apply=True, protect=(target_dir,),
    )
    if receipt["removed"]:
        return (f"rotated {len(receipt['removed'])} disposable build tree(s), "
                f"reclaiming {format_gib(receipt['reclaimed_bytes'])}")
    return None


def retire_product_binaries(root: Path, tests_before=None) -> bool:
    import cargo_product_retention

    result = cargo_product_retention.retire_superseded(root, tests_before=tests_before)
    if result["removed"]:
        print(f"Retired {len(result['removed'])} superseded Datum binaries "
              f"({format_gib(result['reclaimed_bytes'])})", file=sys.stderr)
    for reason in result["deferred"]:
        print(f"Cargo binary retirement deferred: {reason}", file=sys.stderr)
    return bool(result["removed"])


def main(argv: Sequence[str] | None = None) -> int:
    args = _parse_args(sys.argv[1:] if argv is None else argv)
    try:
        if os.environ.get(ACTIVE_GUARD):
            raise ResourcePolicyError(
                "nested Cargo would wait on its parent guard; build matching "
                "CLI/daemon companions before starting the test run"
            )
        target_dir = _target_from_arguments(args.target_dir).resolve()
        build_dir = validate_output_directories(args.command, target_dir)
        policy = load_policy(args.policy)
        with acquire_lock(policy.lock_path, policy.lock_timeout_seconds):
            refuse_native_projects(ROOT / "target")
            if target_dir != ROOT / "target":
                refuse_native_projects(target_dir)
            snapshot = snapshot_resources(target_dir)
            print(
                "Cargo resource preflight: "
                f"target={target_dir} size={format_gib(snapshot.target_bytes)} "
                f"retained_caches={format_gib(snapshot.retained_cache_bytes)} "
                f"target_free={format_gib(snapshot.target_filesystem_free_bytes)} "
                f"tmp_free={format_gib(snapshot.tmp_free_bytes)} "
                f"mem_available={format_gib(snapshot.available_memory_bytes)}",
                file=sys.stderr,
            )
            if policy.target_high_watermark_bytes is not None:
                print(f"Cargo retention ceiling: {format_gib(policy.target_high_watermark_bytes)}; "
                      f"keep {policy.task_target_retention} disposable target(s)", file=sys.stderr)
            for warning in resource_warnings(policy, snapshot):
                print(f"warning: {warning}", file=sys.stderr)
            rotation_trigger = (policy.target_high_watermark_bytes
                                if policy.target_high_watermark_bytes is not None
                                else policy.target_soft_limit_bytes)
            import cargo_build_rotation as rotation
            used = max(snapshot.target_bytes, snapshot.retained_cache_bytes)
            over_count = (not args.check_only and policy.target_high_watermark_bytes is not None
                          and rotation.ring_exceeded(ROOT, policy.task_target_retention, target_dir))
            if (not args.check_only and policy.target_high_watermark_bytes is not None
                    and used > rotation_trigger and retire_product_binaries(ROOT)):
                snapshot = snapshot_resources(target_dir)
                used = max(snapshot.target_bytes, snapshot.retained_cache_bytes)
            if not args.check_only and (used > rotation_trigger or over_count):
                try:
                    rotated = rotate_for_headroom(policy, target_dir)
                except ResourcePolicyError as exc:
                    if used > rotation_trigger:
                        raise
                    rotated = None
                    print(f"Cargo retention deferred: {exc}", file=sys.stderr)
                if rotated is not None:
                    print(f"Cargo resource ring: {rotated}", file=sys.stderr)
                    snapshot = snapshot_resources(target_dir)
                    print(
                        "Cargo resource preflight after rotation: "
                        f"retained_caches={format_gib(snapshot.retained_cache_bytes)}",
                        file=sys.stderr,
                    )
            errors = evaluate_resources(policy, snapshot, args.workload)
            if errors:
                raise ResourcePolicyError("; ".join(errors))
            if args.check_only:
                return 0
            environment = command_environment(
                os.environ, args.workload, target_dir, policy, build_dir=build_dir
            )
            if target_dir != ROOT / "target":
                try:
                    target_dir.mkdir(parents=True)
                    fresh_target = True
                except FileExistsError:
                    if not target_dir.is_dir():
                        raise
                    fresh_target = False
                rotation.touch_stamp(
                    target_dir, workload=args.workload, command=" ".join(args.command[:3]),
                    created_for_build=fresh_target
                )
            scope, budget = memory_scope_command(policy, snapshot)
            if budget is not None:
                print(
                    f"Cargo memory scope: MemoryMax={format_gib(budget)} "
                    "(derived from available memory at launch)",
                    file=sys.stderr,
                )
            elif policy.memory_containment:
                print(
                    "Cargo memory scope unavailable; admission-only memory guard",
                    file=sys.stderr,
                )
            tests_before = None
            if policy.target_high_watermark_bytes is not None and target_dir == build_dir == ROOT / "target":
                import cargo_product_retention

                tests_before = cargo_product_retention.test_snapshot(ROOT, args.command)
            completed = cargo_retention_watch.run(
                args.command, scope=scope, env=environment, limit_bytes=policy.target_high_watermark_bytes,
                measure_bytes=lambda: running_cache_size(policy, target_dir),
            )
            if budget is not None and completed.returncode in (137, -9):
                print(
                    "Cargo guard: the build was terminated by its memory scope "
                    f"(MemoryMax={format_gib(budget)}). The machine lacked spare "
                    "memory for this workload; retry at a quieter moment. The "
                    "Cargo cache is not the cause and purging it will not help. "
                    "A kill during 'Compiling' can leave corrupt incremental "
                    "state (later rust-lld undefined-symbol link failures); "
                    "recover with python3 scripts/manage_cargo_cache.py "
                    "--metadata-only --remove target/debug/incremental --apply "
                    "(or the release path), nothing broader. If the next link "
                    "still fails with undefined hidden anon.*.llvm.* symbols, "
                    "the kill corrupted emitted codegen objects: run "
                    "'cargo clean -p <crate>' for the crate that was compiling "
                    "and rebuild once with CARGO_INCREMENTAL=0, then resume "
                    "ordinary incremental builds.",
                    file=sys.stderr,
                )
            if not completed.returncode and policy.target_high_watermark_bytes is not None:
                retire_product_binaries(ROOT, tests_before)
            return completed.returncode
    except (OSError, subprocess.SubprocessError, ResourcePolicyError) as exc:
        print(f"Cargo resource guard refused execution: {exc}", file=sys.stderr)
        return 75


if __name__ == "__main__":
    raise SystemExit(main())
