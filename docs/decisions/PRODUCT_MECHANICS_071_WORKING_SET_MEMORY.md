# PRODUCT_MECHANICS_071 — Working-set memory: the database is the authority, not the copy in RAM

Status: ENACTED on direct owner direction, 2026-11-29. The directive was given
in conversation, verbatim sequence recorded on dat-dbv2-library-delivery-lyco:

1. "the pad stack work was a good path forward. we just need the peer agents
   to correct how datum loads the entire database into memory."
2. "this is odd behavior for a cad program to load [all] of its digital
   assetts into memory. Cadence Alegra, Altium designer, Solidworks,
   revit.... doe not store there assetts in memory. and the database are very
   fast to access."
3. "datum should work like these examples."

## Principle

Datum's memory use is proportional to the **working set of the operation
being performed**, never to the size of the database. The on-disk store is
the authority and is engineered for on-demand access (the V2 library store is
indexed SQLite; single-asset lookups are sub-millisecond). The engine queries
and validates what an operation touches; it does not copy the store into RAM
and interrogate the copy. "Small enough to fit in memory" is a property the
owner requires of the **database** (the D3 size target), never a behavior the
**engine** may depend on. This is the norm the owner named across the
industry: Allegro pages in the visible region, Altium fetches the placed
component, SolidWorks opens assemblies lightweight, Revit regenerates only
the elements a change touches via dependency lookup.

## Provenance of the defect

No requirement ever carried whole-store residency. Verified 2026-11-29 by
search across all fifteen specs/dbv2/ children and the index: the DBV2
specification contains no in-memory residency requirement (the only matches
are a refusal-time wording and optional query-projection language). The owner
classified the load-everything pattern as hallucinated by the implementing
agents; the ethos clause "the resolved model is the authority" is satisfied
by resolving on demand through the store — authority is about who answers,
not where the bytes sit. Corrections under this decision are therefore
**defect-class work, not optimization**.

## Measured basis (PM051)

On the 2026-11-28/29 full-store coalesce demonstration (282,596 padstacks,
~155 MB of raw payload data, store file 3.81 GB):

- Forward apply: cgroup peak 11,800 MB under a 12 G scope (after three landed
  reduction fixes b0a40a13 / 931b37aa / 5b5f7a5b; before them the run was
  OOM-killed at 12 G three times).
- Undo of the same transaction: OOM-killed at exactly 12,288 MB — undo
  re-materializes the larger pre-collapse state (345,328 active assets).
- The release-manifest admission gate encodes a ~240 MB whole-store manifest
  in memory to measure it.

All three scale with store size, not with the change being validated. The
known offenders at enactment: the commit/validation closure resolve and
re-resolve (library_store/v2/write.rs, library_assets/closure.rs), the
LibraryGraph all-pool-assets build (pool/library_graph.rs), and the manifest
admission encode (library_assets/closure.rs admission gate).

## Decision

1. **No engine path may require whole-store residency.** Commit, undo/redo,
   open, browse, query, import and export load the operation's working set,
   found by indexed dependency lookup against the store, with any whole-store
   traversal performed streaming/batched under a bounded buffer.
2. **The commit/validation path is the first correction** (it is the measured
   failure). Undo/redo inherits the same correction: reconstructing a prior
   generation is itself an operation whose working set is the delta, not the
   generation.
3. **Acceptance bars for corrections under this decision are scaling-shaped
   and fixed outside the work** (PM059/PM051): peak memory at full-store
   scale must not materially exceed the same operation's peak at the
   representative 10% scale (uniform-prefix corpus of the demonstration), and
   ordinary part-sized edit latency must be no worse than at the pinned
   baseline. Exact budget numbers are derived from measurement at unit start
   and recorded with their derivation; no invented absolutes.
4. **Validation semantics may not change.** What is checked stays identical;
   only where the checked data resides changes. The binding A4 constraint
   stands: stored raw bytes remain authoritative for content addressing, and
   any payload-handling change runs the un-ignored real-corpus A4 test.

## Boundaries

- The build-environment governance is PM070 and is unchanged by this record.
- This decision ratifies no new size threshold; the D3 database-size figures
  (700 MB goal / 1.2 GB ceiling) retain their existing owner-stated status.
- The coalesce/padstack path itself is affirmed by the owner ("a good path
  forward") and is not reopened by this record; its remaining demonstration
  items proceed under PM068.
