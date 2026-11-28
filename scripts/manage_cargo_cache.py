#!/usr/bin/env python3
"""Report Cargo cache usage; remove explicitly selected disposable build trees."""

from __future__ import annotations

import argparse
from contextlib import ExitStack
import cargo_build_rotation as rotation
import cargo_cache_metadata as metadata
import cargo_codegen_retention as codegen
import cargo_qa_companions as companions
import cargo_qa_retention as retention
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

import run_cargo_guarded as guard


ROOT = guard.ROOT
ACTIVE_NAMES = {"cargo", "rustc", "datum-gui", "datum-gui-app", "datum-eda", "eda-engine-daem", "eda-engine-daemon"}


def active_processes(proc_root: Path = Path("/proc"), *, builds_only: bool = False) -> list[str]:
    active: list[str] = []
    names = {"cargo", "rustc"} if builds_only else ACTIVE_NAMES
    for process in proc_root.iterdir():
        if not process.name.isdigit():
            continue
        try:
            name = (process / "comm").read_text().strip()
        except FileNotFoundError:
            continue  # Process exited during enumeration.
        if name in names:
            active.append(f"{process.name} ({name})")
    return active


def validate_cleanup_path(root: Path, relative: str) -> Path:
    root = root.resolve()
    lexical = Path(relative)
    if lexical.is_absolute() or ".." in lexical.parts:
        raise guard.ResourcePolicyError(f"expected a repository-relative cache path: {relative}")
    path = root / lexical
    if path.is_symlink() or not path.is_dir() or path.resolve() != path:
        raise guard.ResourcePolicyError(f"cache must be an existing directory without symlink parents: {relative}")
    if (path / guard.EVIDENCE_MARKER).is_file():
        raise guard.ResourcePolicyError(
            f"declared retained evidence ({relative}/{guard.EVIDENCE_MARKER}); "
            "not removable by cache maintenance while the declaration stands"
        )
    archived = path.parent == root / ".datum" and path.name.startswith("agent-cargo-archive-")
    incremental = path in {
        root / "target/debug/incremental", root / "target/release/incremental",
    }
    separate_target = (
        path.parent == root / "target"
        and path.name not in {"debug", "release"}
        and (path / ".rustc_info.json").is_file()
        and any((path / profile / ".cargo-lock").is_file() for profile in ("debug", "release"))
    )
    if not (archived or separate_target or incremental):
        raise guard.ResourcePolicyError(
            f"not an archived or separate Cargo build tree: {relative}; shared target/, "
            "debug/, release/, fixtures and evidence are protected; their incremental/ "
            "subdirectories may be explicitly selected"
        )
    if separate_target:
        cargo_layout = {"debug", "release", "tmp", ".rustc_info.json", "CACHEDIR.TAG"}
        if any(entry.name not in cargo_layout or entry.is_symlink() for entry in path.iterdir()):
            raise guard.ResourcePolicyError(f"mixed-content target requires separate ownership review: {relative}")
    result = subprocess.run(
        ["git", "ls-files", "-z", "--", relative], cwd=root, capture_output=True, check=False,
    )
    if result.returncode or result.stdout:
        raise guard.ResourcePolicyError(f"cannot clean tracked or unverifiable path: {relative}")
    return path


def active_cache_users(paths: list[Path], proc_root: Path, *, uninspectable: list[str] | None = None,
                       include_mappings: bool = False) -> list[str]:
    """Also protect a selected tree running an executable with an unknown name."""
    users: list[str] = []
    for process in proc_root.iterdir():
        if not process.name.isdigit():
            continue
        executable = None
        try:
            executable = (process / "exe").readlink()
        except FileNotFoundError:
            continue
        except PermissionError:
            # Other system users cannot be our development sessions; same-user
            # inspection failures refuse deletion instead of assuming inactivity.
            if process.stat().st_uid != os.getuid():
                continue
            if uninspectable is not None:
                uninspectable.append(process.name)
                if not include_mappings:
                    continue
            else:
                raise
        if executable is not None and any(executable == path or path in executable.parents for path in paths):
            users.append(f"{process.name} ({executable})")
        if include_mappings:
            try:
                mappings = (process / "maps").read_text()
            except FileNotFoundError:
                continue
            except PermissionError:
                if process.stat().st_uid == os.getuid():
                    if executable is not None or uninspectable is None:
                        raise guard.ResourcePolicyError("cannot inspect executable mappings for process " + process.name)
                    # Both proc views are protected. The caller must separately
                    # prove safety through non-runnable metadata or held ELF
                    # write descriptors; this does not assert process idleness.
                continue
            for line in mappings.splitlines():
                fields = line.split(maxsplit=5)
                if len(fields) != 6 or "x" not in fields[1] or not fields[5].startswith("/"):
                    continue
                mapped = Path(fields[5].removesuffix(" (deleted)"))
                if any(mapped == path or path in mapped.parents for path in paths):
                    users.append(f"{process.name} (executable mapping {mapped})")
    return users


def clean_caches(
    root: Path, relative_paths: list[str], lock_path: Path, proc_root: Path = Path("/proc"),
    *, metadata_only: bool = False, apply: bool = True,
) -> None:
    # Share the build guard's lock and fail immediately rather than waiting to
    # delete a cache whose ownership may have changed while this command waited.
    with guard.acquire_lock(lock_path, 0):
        # Only positively admitted, non-runnable incremental metadata may be
        # reclaimed alongside unrelated apps. Ordinary deletion still requires
        # every recognized build/application process to be absent.
        active = active_processes(proc_root, builds_only=metadata_only)
        if active:
            raise guard.ResourcePolicyError("cleanup refused while builds/apps are active: " + ", ".join(active))
        paths = [validate_cleanup_path(root, relative) for relative in relative_paths]
        if metadata_only:
            clean_incremental_metadata(root, relative_paths, paths, proc_root, apply=apply)
            return
        users = active_cache_users(paths, proc_root)
        if users:
            raise guard.ResourcePolicyError("cleanup refused for active cache executables: " + ", ".join(users))
        for path in dict.fromkeys(paths):
            shutil.rmtree(path)
            print(f"Removed {path.relative_to(root.resolve())}")


def clean_incremental_metadata(root: Path, relatives: list[str], paths: list[Path], proc_root: Path, *, apply: bool) -> None:
    # Called only under the same build lock and normal path/tracking checks.
    # Validate the complete batch before considering any process exception.
    if not relatives or any(relative not in metadata.ALLOWED for relative in relatives):
        raise guard.ResourcePolicyError("metadata-only mode requires exclusively exact incremental paths")
    with ExitStack() as stack:
        trees = [stack.enter_context(metadata.MetadataTree(root, relative)) for relative in dict.fromkeys(relatives)]
        snapshots = [tree.capture() for tree in trees]
        uninspectable = []
        users = active_cache_users(paths, proc_root, uninspectable=uninspectable, include_mappings=True)
        if users:
            raise guard.ResourcePolicyError("cleanup refused for active cache executables: " + ", ".join(users))
        for tree, snapshot in zip(trees, snapshots):
            tree.verify_named_root()
            if tree.capture() != snapshot:
                raise guard.ResourcePolicyError("incremental metadata inventory changed before deletion")
        active = active_processes(proc_root, builds_only=True)
        if active:
            raise guard.ResourcePolicyError("cleanup refused while builds/apps are active: " + ", ".join(active))
        files = sum(sum(digest is not None for _, digest in snapshot.values()) for snapshot in snapshots)
        print(f"Validated {files} non-runnable compiler metadata files; {len(uninspectable)} process executables uninspectable (no process-idle assertion).")
        link_updates = {}
        for tree, snapshot in zip(trees, snapshots):
            if apply:
                tree.remove_known(snapshot, link_updates=link_updates)
                print(f"Removed {tree.relative} (explicit metadata-only mode)")
            else:
                print(f"Would remove {tree.relative} (explicit metadata-only mode)")


def report(root: Path) -> None:
    rows: list[tuple[int, str, str]] = []
    logs: list[tuple[int, str]] = []
    for path in sorted((root / "target").iterdir()) if (root / "target").is_dir() else []:
        if not path.is_dir() or path.is_symlink():
            continue
        relative = str(path.relative_to(root))
        if (path / guard.EVIDENCE_MARKER).is_file():
            kind = "declared retained evidence; excluded from cache accounting"
        else:
            try:
                validate_cleanup_path(root, relative)
                kind = "separate Cargo target; remove only after releasing task ownership"
            except guard.ResourcePolicyError:
                kind = "shared cache / fixtures / evidence; retained"
        rows.append((guard._tree_size(path), relative, kind))
        if path.name not in {"debug", "release"}:
            for output in path.glob("*.log"):
                if output.is_file() and not output.is_symlink():
                    logs.append((output.stat().st_size, str(output.relative_to(root))))
    for path in (root / ".datum").glob("agent-cargo-archive-*"):
        if path.is_dir() and not path.is_symlink():
            rows.append((guard._tree_size(path), str(path.relative_to(root)), "archived build output"))
    print(f"Retained target/build-archive total: {guard.format_gib(guard.retained_cache_size(root, root / 'target'))}")
    for size, path, kind in sorted(rows, reverse=True):
        print(f"{guard.format_gib(size):>10}  {path}  [{kind}]")
    if logs:
        print("Largest direct proof logs (included in target usage, not Cargo caches):")
        for size, path in sorted(logs, reverse=True)[:10]:
            print(f"{guard.format_gib(size):>10}  {path}")
    for profile in ("debug", "release"):
        incremental = root / "target" / profile / "incremental"
        if incremental.is_dir() and not incremental.is_symlink():
            relative = incremental.relative_to(root)
            print(f"Rebuildable shared incremental cache: {relative} "
                  f"({guard.format_gib(guard._tree_size(incremental))}; included above)")
            print(f"  python3 scripts/manage_cargo_cache.py --metadata-only --remove {relative}")
            print("  Validates only; apply requires released ownership, no Cargo/rustc and positive "
                  "admission under the build lock. Unrelated runtime apps need not exit.")
    print("Read-only report. To remove a released disposable build tree:")
    print("  python3 scripts/manage_cargo_cache.py --remove <reported-relative-path> --apply")
    print("Cleanup never archives or automatically evicts another task's cache.")
    print("Unmarked proof/fixture directories are retained. Selecting a cache deletes its entire tree;")
    print("review its contents and release ownership first, including any output inside it.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--remove", action="append", default=[], metavar="PATH")
    parser.add_argument("--apply", action="store_true", help="delete the explicitly selected disposable caches")
    parser.add_argument("--rotate", nargs="?", type=int, const=0, default=None, metavar="KEEP",
                        help="evict disposable per-task build trees beyond the newest KEEP "
                             "(default: policy task_target_retention); append --apply to delete")
    parser.add_argument("--metadata-only", action="store_true", help="opt in to positive non-runnable compiler-metadata proof, only for exact target/{debug,release}/incremental; does not assert unknown processes are idle")
    manifests = parser.add_mutually_exclusive_group()
    manifests.add_argument("--qa-companions-manifest", type=Path, help="exact approved immutable QA companion hardlink-dedup manifest; preserves every path and byte")
    manifests.add_argument("--interrupted-codegen-manifest", type=Path, help="exact released interrupted non-runnable compiler-object manifest")
    manifests.add_argument("--released-compiler-manifest", type=Path, help="exact released hashed compiler executable manifest; held writable ELF admission prevents execution")
    manifests.add_argument("--released-compiler-archive-manifest", type=Path, help="exact released non-executable regular compiler .rlib archive manifest")
    parser.add_argument("--manifest-sha256", help="required exact reviewed QA manifest SHA256")
    parser.add_argument("--released-qa-build", action="append", default=[], metavar="target/qa/BUNDLE",
                        help="validate released rebuildable outputs; append --apply to retire binaries only")
    proof = parser.add_mutually_exclusive_group()
    proof.add_argument("--retain-proof-build", metavar="target/qa/BUNDLE")
    proof.add_argument("--resolve-proof-build", metavar="target/qa/BUNDLE")
    parser.add_argument("--owner")
    parser.add_argument("--session")
    parser.add_argument("--issue")
    parser.add_argument("--reason")
    parser.add_argument("--pending-proof")
    parser.add_argument("--result")
    parser.add_argument("--provenance")
    args = parser.parse_args()
    manifest = (args.qa_companions_manifest or args.interrupted_codegen_manifest
                or args.released_compiler_manifest or args.released_compiler_archive_manifest)
    proof_bundle = args.retain_proof_build or args.resolve_proof_build
    if not proof_bundle and any((args.owner, args.session, args.issue, args.reason,
                                 args.pending_proof, args.result, args.provenance)):
        parser.error("proof metadata requires a retain or resolve lifecycle command")
    if proof_bundle and (args.remove or args.apply or args.metadata_only or manifest or args.released_qa_build):
        parser.error("proof lifecycle commands cannot be mixed with other maintenance modes")
    if proof_bundle and (not args.owner or not args.session):
        parser.error("proof lifecycle requires --owner and --session")
    if args.retain_proof_build and (not all((args.issue, args.reason, args.pending_proof)) or args.result or args.provenance):
        parser.error("retain requires --issue, --reason and --pending-proof")
    if args.resolve_proof_build and (not all((args.result, args.provenance)) or args.issue or args.reason or args.pending_proof):
        parser.error("resolve requires --result and --provenance")
    if args.released_qa_build and (args.remove or args.metadata_only or manifest):
        parser.error("released QA retirement cannot be mixed with other cleanup modes")
    if bool(manifest) != bool(args.manifest_sha256):
        parser.error("manifest maintenance requires both manifest and its exact SHA256")
    if manifest and (args.remove or args.metadata_only):
        parser.error("QA companion dedup cannot be mixed with cache removal")
    if args.metadata_only and not args.remove:
        parser.error("--metadata-only requires explicit --remove incremental paths")
    if args.apply and not (args.remove or manifest or args.released_qa_build or args.rotate is not None):
        parser.error("--apply requires at least one --remove path")
    if args.rotate is not None and (args.remove or manifest or args.released_qa_build or proof_bundle):
        parser.error("rotation cannot be mixed with other maintenance modes")
    try:
        if proof_bundle:
            try:
                receipt = retention.proof_lifecycle(ROOT, proof_bundle, guard.load_policy().lock_path,
                    lambda: active_processes(builds_only=True),
                    lambda paths: active_cache_users(paths, Path("/proc"), include_mappings=True),
                    owner=args.owner, session=args.session, issue=args.issue,
                    reason=args.reason, pending=args.pending_proof,
                    result=args.result, provenance=args.provenance)
            except retention.Failure as exc:
                print(json.dumps(exc.receipt, sort_keys=True))
                raise
            print(json.dumps(receipt, sort_keys=True))
        elif args.interrupted_codegen_manifest or args.released_compiler_manifest or args.released_compiler_archive_manifest:
            try:
                receipt = codegen.retire(ROOT, manifest,
                    args.manifest_sha256, guard.load_policy().lock_path,
                    lambda: active_processes(builds_only=True), apply=args.apply,
                    executable=bool(args.released_compiler_manifest),
                    archive=bool(args.released_compiler_archive_manifest))
            except retention.Failure as exc:
                print(json.dumps(exc.receipt, sort_keys=True))
                raise
            print(json.dumps(receipt, sort_keys=True))
        elif args.released_qa_build:
            uninspectable = []
            try:
                receipt = retention.retire(ROOT, args.released_qa_build, guard.load_policy().lock_path,
                    lambda: active_processes(builds_only=True),
                    lambda paths: active_cache_users(paths, Path("/proc"),
                        uninspectable=uninspectable, include_mappings=True),
                    apply=args.apply, retain_metadata=True)
            except retention.Failure as exc:
                exc.receipt["uninspectable_processes"] = sorted(set(uninspectable))
                print(json.dumps(exc.receipt, sort_keys=True))
                raise
            receipt["uninspectable_processes"] = sorted(set(uninspectable))
            print(json.dumps(receipt, sort_keys=True))
        elif args.qa_companions_manifest:
            try:
                receipt = companions.deduplicate(ROOT, args.qa_companions_manifest,
                    args.manifest_sha256, guard.load_policy().lock_path, active_processes, apply=args.apply)
            except companions.Failure as exc:
                print(json.dumps(exc.receipt, sort_keys=True))
                raise
            print(json.dumps(receipt, sort_keys=True))
        elif args.rotate is not None:
            policy = guard.load_policy()
            keep = args.rotate or policy.task_target_retention
            uninspectable = []
            with guard.acquire_lock(policy.lock_path, 0):
                receipt = rotation.rotate(
                    ROOT, keep,
                    lambda: active_processes(builds_only=True),
                    lambda paths: active_cache_users(paths, Path("/proc"),
                        uninspectable=uninspectable, include_mappings=True),
                    apply=args.apply)
            receipt["uninspectable_processes"] = sorted(set(uninspectable))
            print(rotation.describe(receipt))
            if not args.apply and receipt["selected"]:
                print("Dry run only; append --apply to rotate these trees out.")
        elif not args.remove:
            report(ROOT)
        elif args.metadata_only:
            clean_caches(ROOT, args.remove, guard.load_policy().lock_path, metadata_only=True, apply=args.apply)
        elif args.apply:
            clean_caches(ROOT, args.remove, guard.load_policy().lock_path)
        else:
            for relative in args.remove:
                path = validate_cleanup_path(ROOT, relative)
                print(f"Would remove {relative}: {guard.format_gib(guard._tree_size(path))}")
            print("Dry run only; append --apply to remove these explicitly selected caches.")
        return 0
    except (OSError, subprocess.SubprocessError, guard.ResourcePolicyError) as exc:
        print(f"Cargo cache maintenance refused: {exc}", file=sys.stderr)
        return 75


if __name__ == "__main__":
    raise SystemExit(main())
