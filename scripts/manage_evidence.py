#!/usr/bin/env python3
"""Report task-evidence usage in .datum/scratch; remove explicitly selected
expired or orphan evidence directories.

Ownership is derived, never declared: an evidence directory is owned by the
tracker issues and Frontier entries whose recorded text points into it (the
`DEMO: ... evidence=` convention in AGENTS.md). There is no separate artifact
ledger — the tracker and the structured Frontier are the registry.

Liveness (first match wins, per top-level scratch directory):
  pinned   referenced from specs/active_frontier.json — never removable here
  open     referenced by an issue that is not closed — never removable here
  retained referenced only by closed issues, newest closure within the horizon
  expired  referenced only by closed issues, older than the horizon
  orphan   referenced by nothing

Removal (``--remove NAME ...``) accepts only expired/orphan directories, each
named explicitly, and refuses while cargo/rustc or Datum binaries are running
(shared guard with scripts/manage_cargo_cache.py). The horizon is advisory
retention, not a build gate: nothing here ever blocks a build or a commit.

Defect flags in the report: any file over 50 MB inside an evidence directory
(binaries belong as hash pins, never copies) and any directory over 100 MB.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import shutil
import sys
from pathlib import Path

import manage_cargo_cache as cache

ROOT = cache.ROOT
SCRATCH = ROOT / ".datum" / "scratch"
POINTER = re.compile(r"\.datum/scratch/([A-Za-z0-9._-]+)")
FRACTION = re.compile(r"(\.\d{1,6})\d*")
BIG_FILE = 50 * 1024 * 1024
BIG_DIR = 100 * 1024 * 1024


def parse_when(value: str | None) -> dt.datetime | None:
    if not isinstance(value, str) or not value:
        return None
    text = FRACTION.sub(r"\1", value.strip()).replace("Z", "+00:00")
    try:
        return dt.datetime.fromisoformat(text)
    except ValueError:
        return None


def issue_references(issues_path: Path) -> tuple[dict[str, list[dict]], int]:
    """Map top-level scratch dir name -> issues whose record text names it.

    Returns the map and the count of malformed export lines. Removal refuses
    when that count is nonzero: a corrupt line could hide an owner.
    """
    refs: dict[str, list[dict]] = {}
    malformed = 0
    try:
        lines = issues_path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        raise SystemExit(f"tracker export unreadable: {error}")
    for line in lines:
        if not line.strip():
            continue
        try:
            record = json.loads(line)
        except ValueError:
            malformed += 1
            continue
        for name in set(POINTER.findall(json.dumps(record))):
            refs.setdefault(name, []).append(record)
    return refs, malformed


def frontier_references(frontier_path: Path) -> set[str]:
    try:
        text = frontier_path.read_text(encoding="utf-8")
    except OSError as error:
        # Fail closed: an unreadable Frontier could hide a pin.
        raise SystemExit(f"frontier unreadable: {error}")
    return set(POINTER.findall(text))


def directory_size(path: Path) -> tuple[int, list[Path]]:
    total, big = 0, []
    for entry in path.rglob("*"):
        try:
            if entry.is_file() and not entry.is_symlink():
                size = entry.stat().st_size
                total += size
                if size > BIG_FILE:
                    big.append(entry)
        except OSError:
            continue
    return total, big


def classify(now: dt.datetime, horizon_days: int) -> tuple[list[dict], int]:
    issues, malformed = issue_references(ROOT / ".beads" / "issues.jsonl")
    pinned = frontier_references(ROOT / "specs" / "active_frontier.json")
    rows: list[dict] = []
    if not SCRATCH.is_dir():
        return rows, malformed
    for entry in sorted(SCRATCH.iterdir()):
        if not entry.is_dir() or entry.is_symlink():
            continue
        name = entry.name
        if not re.fullmatch(r"[A-Za-z0-9._-]+", name):
            # Fail closed: a name the pointer class cannot express may be
            # owned without being detectable; never let it reach orphan.
            size, big = directory_size(entry)
            rows.append({"name": name, "state": "retained", "bytes": size,
                         "owners": ["(unclassifiable name)"],
                         "oversize_files": [str(p.relative_to(ROOT)) for p in big]})
            continue
        owners = issues.get(name, [])
        open_owners = [i for i in owners if i.get("status") != "closed"]
        closed_owners = [i for i in owners if i.get("status") == "closed"]
        closures = [parse_when(i.get("closed_at")) for i in closed_owners]
        unknown_closure = any(c is None for c in closures)
        closures = [c for c in closures if c is not None]
        if name in pinned:
            state = "pinned"
        elif open_owners:
            state = "open"
        elif unknown_closure:
            # Fail closed: an owner closed at an unknown time is kept.
            state = "retained"
        elif closures:
            age = (now - max(closures)).days
            state = "retained" if age <= horizon_days else "expired"
        else:
            state = "orphan"
        size, big = directory_size(entry)
        rows.append({
            "name": name, "state": state, "bytes": size,
            "owners": sorted({i.get("id", "?") for i in owners}),
            "oversize_files": [str(p.relative_to(ROOT)) for p in big],
        })
    return rows, malformed


def fmt(size: int) -> str:
    value = float(size)
    for unit in ("B", "KiB", "MiB", "GiB"):
        if value < 1024 or unit == "GiB":
            return f"{value:.1f} {unit}"
        value /= 1024
    return f"{value:.1f} GiB"


def report(rows: list[dict], as_json: bool) -> None:
    if as_json:
        print(json.dumps(rows, indent=1))
        return
    order = {"pinned": 0, "open": 1, "retained": 2, "expired": 3, "orphan": 4}
    total = sum(r["bytes"] for r in rows)
    reclaimable = sum(r["bytes"] for r in rows if r["state"] in {"expired", "orphan"})
    for row in sorted(rows, key=lambda r: (order[r["state"]], -r["bytes"])):
        owners = ",".join(row["owners"]) or "-"
        flag = " [>100MiB]" if row["bytes"] > BIG_DIR else ""
        print(f"{row['state']:8} {fmt(row['bytes']):>10}  {row['name']}  "
              f"owners={owners}{flag}")
        for oversize in row["oversize_files"]:
            print(f"         DEFECT >50MiB file: {oversize}")
    print(f"total {fmt(total)}; reclaimable (expired+orphan) {fmt(reclaimable)}")


def remove(rows: list[dict], names: list[str], malformed: int = 0) -> int:
    if malformed:
        print(f"refusing all removal: {malformed} malformed tracker export "
              "line(s) could hide an owner; repair the export first",
              file=sys.stderr)
        return 1
    active = cache.active_processes()
    if active:
        print("refusing removal while builds or Datum processes are active: "
              + ", ".join(active), file=sys.stderr)
        return 1
    by_name = {r["name"]: r for r in rows}
    failures = 0
    for name in names:
        row = by_name.get(name)
        if row is None:
            print(f"refuse {name}: not a top-level scratch directory", file=sys.stderr)
            failures += 1
        elif row["state"] not in {"expired", "orphan"}:
            print(f"refuse {name}: state is {row['state']}, not expired/orphan",
                  file=sys.stderr)
            failures += 1
        else:
            shutil.rmtree(SCRATCH / name)
            print(f"removed {name} ({fmt(row['bytes'])}, was {row['state']})")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--horizon-days", type=int, default=30,
                        help="retention horizon for closed-task evidence (default 30)")
    parser.add_argument("--remove", nargs="+", metavar="NAME",
                        help="explicitly remove these expired/orphan directories")
    parser.add_argument("--json", action="store_true", help="JSON report")
    args = parser.parse_args(argv)
    rows, malformed = classify(dt.datetime.now(dt.timezone.utc), args.horizon_days)
    if args.remove:
        return remove(rows, args.remove, malformed)
    if malformed:
        print(f"warning: {malformed} malformed tracker export line(s); "
              "removal is refused until repaired", file=sys.stderr)
    report(rows, args.json)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except BrokenPipeError:  # report piped into head/less; not an error
        sys.exit(0)
