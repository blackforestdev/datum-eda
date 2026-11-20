#!/usr/bin/env python3
"""PM059 strike-bound commit gate (owner-ratified redesign, 2026-11-20).

Refuses a commit whose message cites a Beads task that has accumulated
STRIKE_BOUND submitted demonstration/review failures since its last recorded
manager disposition. This is the mechanical half of PM059's bounded-failure
rule: iteration N+1 cannot land; the task must carry a `DISPOSITION:` entry
from the project manager (or owner) first.

Conventions (recorded in AGENTS.md):
  note line `DEMO: candidate=<commit> surface=<gui|cli> result=PASS|FAIL ...`
  note line `DISPOSITION: <shrink|re-pin|defer|reassign|owner> ...`

STRIKE_BOUND is owner-tunable. Rationale for 2 (owner-ratified 2026-11-20):
attempt two carries everything learned from failure one; further iteration has
produced grinding, not fixes (GP-era record). PM051 applies to changing it.

Failure posture: the gate refuses only on a confident count. An unreadable
tracker export is reported to stderr without blocking, and a JSON-corrupt
export line is skipped, so a corrupt line cannot brick every commit.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

STRIKE_BOUND = 2
ISSUE_ID = re.compile(r"\bdat-[a-z0-9][a-z0-9-]*[a-z0-9]\b")
DEMO_FAIL = re.compile(r"^\s*DEMO:.*\bresult=FAIL\b", re.MULTILINE)
DISPOSITION = re.compile(r"^\s*DISPOSITION:\s*(shrink|re-pin|defer|reassign|owner)\b",
                         re.MULTILINE)


def issue_notes(root: Path, wanted: set[str]) -> dict[str, str]:
    """Collect note text per wanted issue id from the beads JSONL export."""
    notes: dict[str, list[str]] = {issue: [] for issue in wanted}
    path = root / ".beads" / "issues.jsonl"
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        print(f"check_strike_bound: tracker export unreadable ({error}); "
              "strike bound not evaluated", file=sys.stderr)
        return {}
    for line in lines:
        if not line.strip():
            continue
        try:
            record = json.loads(line)
        except ValueError:
            continue  # One corrupt export line never blocks unrelated commits.
        issue = record.get("id")
        if issue in notes:
            for value in record.values():
                if isinstance(value, str):
                    notes[issue].append(value)
                elif isinstance(value, list):
                    notes[issue].extend(v for v in value if isinstance(v, str))
                    notes[issue].extend(
                        json.dumps(v) for v in value if isinstance(v, dict))
                elif isinstance(value, dict):
                    notes[issue].append(json.dumps(value))
    return {issue: "\n".join(text) for issue, text in notes.items()}


def failures_since_disposition(text: str) -> int:
    """Count DEMO FAIL entries after the final DISPOSITION entry."""
    cut = 0
    for match in DISPOSITION.finditer(text):
        cut = match.end()
    return len(DEMO_FAIL.findall(text[cut:]))


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: check_strike_bound.py <commit-msg-file>", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parent.parent
    try:
        message = Path(sys.argv[1]).read_text(encoding="utf-8")
    except OSError as error:
        print(f"check_strike_bound: cannot read commit message ({error})",
              file=sys.stderr)
        return 2
    cited = set(ISSUE_ID.findall(message))
    if not cited:
        return 0
    blocked: list[str] = []
    for issue, text in issue_notes(root, cited).items():
        count = failures_since_disposition(text)
        if count >= STRIKE_BOUND:
            blocked.append(f"{issue} ({count} recorded submission failures)")
    if blocked:
        print("commit-msg: REJECTED by the PM059 strike bound.", file=sys.stderr)
        for item in sorted(blocked):
            print(f"  {item}: two submission failures require a manager "
                  "DISPOSITION entry in the task before further landings "
                  "(PM059, Bounded failure).", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
