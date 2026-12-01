"""Read Cargo resource policies and apply the owner's shared retention limits."""
from __future__ import annotations

import json
import os
import subprocess
from dataclasses import dataclass, replace
from pathlib import Path

GIB = 1024**3
ROOT = Path(__file__).resolve().parents[1]
DEFAULT_POLICY = Path(__file__).with_name("cargo_resource_policy.json")
#: Machine-local tightening/overrides; untracked, never travels with the repo
#: (PRODUCT_MECHANICS_070: committed policy carries portable invariants only).
LOCAL_POLICY_NAME = "cargo_resource_policy.local.json"


class ResourcePolicyError(RuntimeError):
    """A Cargo invocation would violate the repository resource policy."""


@dataclass(frozen=True)
class ResourcePolicy:
    lock_path: Path
    lock_timeout_seconds: int
    minimum_tmp_free_bytes: int
    minimum_target_filesystem_free_bytes: int
    target_soft_limit_bytes: int
    #: Optional absolute ceiling. The committed policy carries none; a machine
    #: that wants one declares it in the untracked local override file.
    target_high_watermark_bytes: int | None
    forbid_tmp_target: bool
    proof_incremental: bool
    #: Disposable per-task build trees kept by the rotation ring.
    task_target_retention: int = 3
    #: Memory a build workload needs available at admission. A compile's
    #: working set is a property of the workload, not the machine.
    minimum_available_memory_bytes: int = 8 * GIB
    #: Headroom kept outside the build's memory scope for the rest of the system.
    memory_scope_reserve_bytes: int = 2 * GIB
    #: Contain the build in a transient cgroup scope so exhaustion kills the
    #: build cleanly instead of letting the kernel pick a victim.
    memory_containment: bool = True


def _retention(value: object) -> int:
    if not isinstance(value, int) or isinstance(value, bool) or value < 1:
        raise ResourcePolicyError("task_target_retention must be a positive integer")
    return value


def _gib(value: object, field: str) -> int:
    if not isinstance(value, int) or isinstance(value, bool) or value < 0:
        raise ResourcePolicyError(f"{field} must be a non-negative integer")
    return value * GIB


def _gib_optional(value: object, field: str) -> int | None:
    return None if value is None else _gib(value, field)


def _read_policy(path: Path) -> ResourcePolicy:
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ResourcePolicyError(f"cannot load Cargo resource policy {path}: {exc}") from exc
    if document.get("schema_version") != 1:
        raise ResourcePolicyError("unsupported Cargo resource policy schema")
    local = path.with_name(LOCAL_POLICY_NAME)
    if local.is_file():
        try:
            overrides = json.loads(local.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            raise ResourcePolicyError(f"cannot load local Cargo policy override {local}: {exc}") from exc
        if not isinstance(overrides, dict) or "schema_version" in overrides:
            raise ResourcePolicyError(
                f"local Cargo policy override must be a key table without schema_version: {local}"
            )
        document.update(overrides)
    lock_path = document.get("lock_path")
    timeout = document.get("lock_timeout_seconds")
    if not isinstance(lock_path, str) or not lock_path.startswith("/"):
        raise ResourcePolicyError("lock_path must be an absolute path")
    if not isinstance(timeout, int) or isinstance(timeout, bool) or timeout <= 0:
        raise ResourcePolicyError("lock_timeout_seconds must be a positive integer")
    return ResourcePolicy(
        lock_path=Path(lock_path),
        lock_timeout_seconds=timeout,
        minimum_tmp_free_bytes=_gib(
            document.get("minimum_tmp_free_gib"), "minimum_tmp_free_gib"
        ),
        minimum_target_filesystem_free_bytes=_gib(
            document.get("minimum_target_filesystem_free_gib"),
            "minimum_target_filesystem_free_gib",
        ),
        target_soft_limit_bytes=_gib(
            document.get("target_soft_limit_gib"), "target_soft_limit_gib"
        ),
        target_high_watermark_bytes=_gib_optional(
            document.get("target_high_watermark_gib"), "target_high_watermark_gib"
        ),
        task_target_retention=_retention(document.get("task_target_retention", 3)),
        forbid_tmp_target=document.get("forbid_tmp_target") is True,
        proof_incremental=document.get("proof_incremental") is True,
        minimum_available_memory_bytes=_gib(
            document.get("minimum_available_memory_gib", 8),
            "minimum_available_memory_gib",
        ),
        memory_scope_reserve_bytes=_gib(
            document.get("memory_scope_reserve_gib", 2), "memory_scope_reserve_gib"
        ),
        memory_containment=document.get("memory_containment", True) is True,
    )



def registered_worktrees(root: Path) -> list[Path]:
    data = subprocess.check_output(
        ["git", "-C", str(root), "worktree", "list", "--porcelain", "-z"]
    )
    roots = [Path(os.fsdecode(field[9:])) for field in data.split(b"\0")
             if field.startswith(b"worktree ")]
    if not roots:
        raise ResourcePolicyError("Git returned no worktrees for build accounting")
    return roots


def load_policy(path: Path = DEFAULT_POLICY) -> ResourcePolicy:
    requested = _read_policy(path)
    primary = (registered_worktrees(ROOT)[0] if (ROOT / ".git").is_file() else ROOT)
    owner_path = primary / "scripts" / DEFAULT_POLICY.name
    # Compare lexical paths. A symlink can share the JSON file while loading
    # a different local override alongside the symlink.
    if path.absolute() == owner_path:
        return requested
    owner = _read_policy(owner_path)
    limits = [n for n in (owner.target_high_watermark_bytes,
                          requested.target_high_watermark_bytes) if n is not None]
    return replace(requested, lock_path=owner.lock_path,
                   target_high_watermark_bytes=min(limits, default=None),
                   task_target_retention=min(requested.task_target_retention, owner.task_target_retention),
                   minimum_target_filesystem_free_bytes=max(requested.minimum_target_filesystem_free_bytes,
                                                             owner.minimum_target_filesystem_free_bytes))
