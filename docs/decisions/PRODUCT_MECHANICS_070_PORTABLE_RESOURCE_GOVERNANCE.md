# PRODUCT_MECHANICS_070 — Portable resource governance for builds and evidence

Status: ENACTED on direct owner direction, 2026-11-28 (verbatim: "I dont
think that a swap file is the best plan. this is a development that will be
moved between computers via Github. the issue is not the ammount of resources
this computer has its the way that the governance documents manage the
development."), with the three mechanisms below each individually
owner-approved in the same session. Supersedes the interim absolute-ceiling
raise b46e0e26 (40→60 GiB), which had the same defect as the number it
replaced.

## Principle

Committed resource governance carries only portable invariants — rules that
are correct on any machine the repository lands on. Machine facts (how much
memory and disk exist right now) are discovered at launch, never committed.
Machine-specific absolutes live in an untracked local override file that does
not travel through Git.

## Decision

1. **The committed absolute cache ceiling is removed.**
   `scripts/cargo_resource_policy.json` no longer carries
   `target_high_watermark_gib`. The portable invariants remain: minimum free
   space on the target filesystem (20 GiB), minimum /tmp reserve (6 GiB), the
   advisory soft target (20 GiB), and the rotation ring
   (`task_target_retention`). Rotation now triggers at the soft target when
   no absolute ceiling is declared. A machine that wants an absolute ceiling
   declares `target_high_watermark_gib` in
   `scripts/cargo_resource_policy.local.json` (gitignored); the override file
   is a key table merged over the committed document and may not carry
   `schema_version`. History: the committed 40 GiB ceiling, correct when
   tuned, refused the owner's own GUI open-project build on 2026-11-28 while
   the filesystem had 117 GiB free.

2. **Builds are admitted against available memory and contained in a
   transient cgroup scope.** The guard reads `MemAvailable` at preflight and
   refuses, with the cause named, when it is below
   `minimum_available_memory_gib` (committed default 8). A compile's working
   set is a property of the workload, not the machine, so this floor is a
   committed number with measured derivation (PM051): on 2026-11-28 the
   kernel OOM-killed a dev-profile rustc at 6.2 GiB anon-rss (12:10:06, pid
   2099004) and a thin-LTO rustc at 9.7 GiB anon-rss (12:18:48, pid 2101194);
   8 GiB admits the dev workload and the containment budget below carries the
   rest. Admitted builds run under `systemd-run --user --scope` with
   `MemoryMax = max(MemAvailable − memory_scope_reserve_gib, floor)` derived
   at launch, so memory exhaustion kills the build's own scope with an
   attributable guard message instead of letting the kernel pick a victim.
   Where no user manager is usable the guard says so and falls back to
   admission-only. The guard's refusal and kill messages state explicitly
   that the Cargo cache is not the cause: the 2026-11-28 kills were twice
   misdiagnosed into cache purges that forced the full recompiles that were
   themselves the OOM victims.

3. **Declared evidence is not rebuildable cache.** A tree whose root carries
   `.datum-retained-evidence.json` (owner/bead, date, decision, reason) is
   excluded from build-cache accounting, skipped by the rotation ring, and
   refused by cache removal while the declaration stands. The marker is
   honored only outside the shared profile caches and never on a walk root,
   so it cannot exempt `target/debug`, `target/release` or an active build
   target; placing a marker to shelter rebuildable output from accounting is
   a governance violation, not a mechanism. History: 24.5 GiB of DBV2 salvage
   evidence parked under `target/` consumed the build budget and contributed
   to the 2026-11-28 refusals. The two salvage trees
   (`target/dbv2-library-delivery-lyco`, `target/dat-dbv2-library-delivery-lyco`)
   are declared under `dat-dbv2-library-delivery-lyco` and retire with the
   salvage close.

## Amendment (2026-11-28, same day, after the first scope kill in service)

A scope-killed rustc can leave corrupt incremental state whose signature is
a later deterministic rust-lld undefined-hidden-symbol link failure; the
first such kill cost a lane a diagnosis round-trip. Two guard changes:
(1) the scope-kill message now names that failure mode and the exact
governed recovery (`manage_cargo_cache.py --metadata-only --remove
target/debug/incremental --apply`), nothing broader; (2) when the derived
scope budget is below `parallel_build_minimum_budget_gib` (committed
default 16, derived from the measured 4.3+5.9 GiB concurrent engine rustc
pair of 2026-11-28), the guard sets `CARGO_BUILD_JOBS=1` unless the caller
chose a job count, so a doomed parallel build is serialized instead of
admitted and killed.

## Amendment 2 (2026-11-29, owner revocation of the serialization rules)

Guard change (2) above is REVOKED on direct owner order ("get rid of the
rule"), given after the owner observed a build running one core with memory
to spare. The owner is correct on the authority question: the JOBS=1
forcing was added by the coordinating session under this record's umbrella
without separate owner ratification, and the companion "one heavy run at a
time" discipline between sessions was likewise coordinator-imposed, never
owner-ratified. Both are withdrawn: the guard no longer sets
`CARGO_BUILD_JOBS`, `parallel_build_minimum_budget_gib` is removed from the
policy and the loader, and sessions may run builds concurrently. Admission
(the 8 GiB floor) and per-build containment (the derived MemoryMax scope)
remain in force as the individually owner-approved mechanisms; a build that
exceeds its scope is still killed attributably and recovered by the recipe
in Amendment 1. Callers remain free to pass their own job count.

## Boundaries

- Inter-session build scheduling is unconstrained (the former
  one-rustc-at-a-time discipline was revoked by Amendment 2); admission and
  containment bound damage, they do not schedule.
- Product-side memory behavior is governed separately: whole-store
  operations stream within host policy bounds (PM068 lane work); this record
  governs the build environment only.
- `manage_cargo_cache.py` authority is unchanged: accounting selects, it
  never deletes; evidence markers narrow what may be selected.

Acceptance (graded at landing): the guard admits a build on this machine
with no local override present; a 4 GiB-available snapshot is refused naming
memory, not cache; the marked salvage trees contribute zero charged paths,
are absent from `rotatable_trees` and are refused by
`validate_cleanup_path`; a local override declaring a ceiling restores the
absolute refusal verbatim. Verified by direct invocation of the policy
functions at landing; the containment scope is exercised by the first
guarded build after landing and its `Cargo memory scope:` preflight line.
