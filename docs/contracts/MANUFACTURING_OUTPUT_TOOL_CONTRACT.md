# Manufacturing Output Tool Contract

Status: draft implementation-spec 2026-06-19; derived from ratified
PRODUCT_MECHANICS 000-012.

## Driven by

- `docs/audits/scope-integration/DATUM_PRODUCT_MECHANICS_IMPLEMENTATION_READINESS_AUDIT.md`
  (ratified mechanism vocabulary and cross-doc invariants)
- `docs/decisions/PRODUCT_MECHANICS_000B_VIEW_COMPOSITION_AND_LIVE_PRODUCTION.md`
  (T0/T1 production projections; T0 is exporter and equivalence oracle)
- `docs/decisions/PRODUCT_MECHANICS_000D_STORAGE_AND_VERSIONING_MODEL.md`
  (source shards as partitions; `model_revision`)
- `docs/decisions/PRODUCT_MECHANICS_001_CANONICAL_EDIT_MODEL.md`
  (single `commit()` + journaled `TransactionRecord`)
- `docs/decisions/PRODUCT_MECHANICS_004_AI_TOOLING_CONTRACT.md`
  (shared CLI/MCP/query/check/artifact/proposal/commit contract classes)
- `docs/decisions/PRODUCT_MECHANICS_010_INDUSTRY_STANDARDS_COMPLIANCE.md`
  (evidence-based posture; no certification claims)
- `docs/decisions/PRODUCT_MECHANICS_012_APPLICATION_QUALITY_BAR.md`
  (projection honesty, ZoneFill honesty, artifact traceability, no
  private writers)

## Purpose & Scope

This contract defines the concrete authoring/tool surface for the
**manufacturing output** domain: the deterministic fabrication and
assembly artifacts Datum projects from the resolved `DesignModel` —
Gerber (RS-274X) layer sets, NC/Excellon drill, BOM, pick-and-place,
and (deferred) panel outputs.

The domain has exactly one mutation primitive and one projection
primitive:

- The **OutputJob** is the only authored manufacturing state. It is a
  source shard, created/edited/deleted through the single `commit()`
  path and journaled. It is configuration, not an artifact.
- The **manufacturing-set projection** is the only generation surface.
  Artifacts are derived state keyed to `model_revision`, never source
  authority, and never produced through `commit()`. Which artifacts a
  run emits is an `--include` *parameter*, not a separate tool. Panel
  is a `--panel`/`--context` parameter on the same generate verb, not a
  parallel pipeline.

In scope: OutputJob authoring; manufacturing-set generation and its
validate/compare/manifest/inspect oracle verbs; artifact traceability
metadata; ZoneFill-honest copper projection. Out of scope (referenced,
not redefined): the seven shared operations (session/context, query,
check, propose, commit, artifact, journal) defined once in
`docs/contracts/AI_CLI_MCP_TOOL_SURFACE.md`; schematic/PCB/library/rules
authoring;
standards-report content (PRODUCT_MECHANICS_010).

## Reference-Tool Survey (with the lean rationale)

**Altium Designer (primary reference).** The OutJob is the single
artifact-orchestration object: output generators (Gerber, ODB++,
IPC-2581, NC Drill, BOM, PnP, assembly, 3D) are bound to output
containers once and regenerated deterministically. Load-bearing: the
OutJob abstraction and the single "Generate Outputs" action over the
job. Ceremony: per-generator modal dialogs and the separate CAMtastic
editor. The lean lesson is decisive — Altium has **one** generate
action over a saved config, **not N** per-format export commands.
Fan-out-by-config, never fan-out-by-tool.

**KiCad 8.x.** `kicad-cli pcb export gerbers/drill/pos` plus the newer
"Output Jobs" jobset: one job file, one runnable command, deterministic
outputs. Load-bearing: the headless jobset. Ceremony: the per-format
GUI dialogs duplicate the CLI. The jobset is direct proof that a single
export verb over a saved config beats a wall of per-format verbs.

**OrCAD / Cadence Allegro.** Artwork/film-control as a *named* output
set; NC Drill with legend; IPC-2581/ODB++; and the Panel Editor as a
*distinct* artifact that never edits the source board. Load-bearing:
named output set + panel-isolation. Ceremony: heavy per-film parameter
dialogs.

**Horizon EDA.** Gerber export with a *saveable* export-settings blob
persisted in the project (a lightweight output job), and BOM sourced
from the canonical part, not a free string. Load-bearing: export
settings as journaled project data + part-keyed BOM — directly
validates Datum's OutputJob-as-authored-state and the
`ComponentInstance`-keyed BOM invariant.

**Lean rationale.** Every reference tool that scaled converged on one
saved config object and one generate action. The redundant pattern is
a per-format/per-layer command wall. Datum therefore exposes three
surfaces, not nine; the production engineering value is in three real
adds (OutputJob authored state, artifact traceability, ZoneFill
honesty), none of which is a new tool.

## Tool Inventory

### Tool 1 — `output-job` (the single authored manufacturing-plan object)

The only mutation surface in the domain. Everything else is projection.

- **(1) Manual UI action:** User opens the Output Job editor, names a
  job, selects board + variant context, ticks the artifact scopes to
  include (gerber-set, drill, bom, pnp, assembly), sets prefix / units
  / format, and saves. This is the one place outputs are configured;
  regeneration is a single later action. Mirrors Altium OutJob, KiCad
  jobset, and Horizon saved export-settings.
- **(2) Operation it emits:** A typed `OperationBatch` of
  `{CreateOutputJob | SetOutputJob | DeleteOutputJob}` through the
  single `commit()` path, producing one journaled `TransactionRecord`.
  `OutputJob` is authored source state persisted as a manufacturing-plan
  shard; generated artifacts remain derived. Manual single-object UI edits
  may be direct journal commits when they are local, visible, and undoable.
  Terminal-launched agents, AI tools, scripted/bulk changes, and panel/plan
  edits default to canonical `datum-eda proposal ...` authoring so production
  source mutation remains reviewable before apply.
- **(3) CLI command:** Current compatibility commands are
  `project create-gerber-output-job`, `project update-output-job`,
  `project delete-output-job`, `project create-manufacturing-plan`,
  `project update-manufacturing-plan`, `project delete-manufacturing-plan`,
  `project create-panel-projection`, `project update-panel-projection`,
  `project delete-panel-projection`, and the related `project query`
  production views.
  The target remains one coherent
  `datum-eda project output-job {create|edit|delete|list|show}` noun with
  include/job/variant scoping instead of separate compatibility verbs.
- **(4) MCP / AI tool:** `project_output_job_upsert` /
  `project_output_job_list`, CLI-bridged via
  `mcp-server/server_runtime.py:_run_cli_json`. `upsert` collapses
  create + edit. **GAP — not yet implemented.**
- **(5) AI query / context needed:** Read-only via the shared
  `datum-eda query` namespace — current `model_revision`, available
  variants, stackup layer kinds (from the gerber plan), existing output
  jobs, and which artifact scopes the resolved board supports. No new
  per-domain read tool.
- **(6) Validating checks:** Reuse `ProjectResolver` shard-version and
  reference validation; reject jobs referencing a nonexistent variant
  or layer. `SetOutputJob` is a journaled transaction, so undo/redo
  works through the shared journal.
- **(7) Proof slice:** On the imported `datum-test` native project,
  create an output job selecting gerber-set + drill + bom + pnp, commit,
  undo, redo; assert a journal `TransactionRecord` exists for each and
  that the base board shards are byte-unchanged across the cycle.
- **(8) Explicitly not-supported-yet:** Full output-job family scoping is
  not complete. Current support includes Gerber-set compatibility creation,
  generic `create-output-job --include <scope>[,<scope>...]` for
  gerber-set/manufacturing-set/bom/pnp/drill/all, stored variant context,
  name/manufacturing-plan/variant edit, delete, query, and generated
  artifact/run linkage for matching prefixes. Canonical `artifact generate
  --output-job <uuid>` executions, including the MCP `run_output_job`
  compatibility bridge, now persist one aggregate `OutputJobRun` for the
  command instead of one run per generated artifact. Delete UI exposure and the
  final noun-shaped command taxonomy remain pending.

### Tool 2 — `manufacturing-set` projection (one export verb + oracle)

One export verb whose included artifacts are an `--include` parameter,
plus its validate/compare/manifest/inspect oracle verbs reading one T0
projection. This subsumes the former separate gerber-set / drill / bom /
pnp export tools — they are now `--include` scopes.

- **(1) Manual UI action:** User picks an output job (or the default
  "all"), picks an output directory, and clicks Generate; Datum writes
  the gerber set, NC/Excellon drill, BOM, and PnP, then shows the
  artifact list with traceability metadata. The same surface answers
  "what files *should* exist" (manifest), "are they present" (inspect),
  and "do they match the projection" (validate/compare).
- **(2) Operation it emits:** **None.** Export and its oracle verbs are
  derived projections and correctly do not call `commit()`. Export
  *records* an Artifact manifest (`model_revision` + output-job id +
  variant + generator version + per-file content hash). Existing code:
  `command_project_manufacturing.rs:export_native_project_`
  `manufacturing_set` composes `bom + pnp + drill.csv + drill.drl +`
  gerber-set via `command_project_gerber_plan.rs:export_native_`
  `project_gerber_set`. First T0 convergence now exists for the oracle
  readers and export path now share a manufacturing projection helper for
  expected artifact entries and Gerber plan context, so report, manifest,
  inspect, validate, compare, and export use the same T0 artifact plan.
- **(3) CLI command:** `datum-eda project export-manufacturing-set <root>`
  `--output-dir <dir> [--include gerber-set,drill,bom,pnp]`
  `[--output-job <uuid>] [--job <name>] [--variant <v>] [--prefix <p>]`. Export EXISTS, and the
  current compatibility export/validate/compare surfaces accept `--variant`
  for BOM/PnP population filtering. Stored OutputJobs now accept comma-separated
  include scopes; `run-output-job` honors the saved include list; and direct
  export/validate/compare/manifest/inspect now accept `--include`,
  `--output-job <uuid>`, and `--job <name>` to inherit a stored job's prefix,
  variant, and include list. Name matching is exact and ambiguous duplicate
  names are rejected. OutputJob create/update and canonical artifact execution
  now store and honor variant context for manufacturing-set and direct BOM/PnP
  population.
  Oracle verbs EXIST:
  `validate-manufacturing-set`, `compare-manufacturing-set`,
  `manifest-manufacturing-set`, `inspect-manufacturing-set`. The
  per-domain export-gerber-set / export-bom / export-pnp /
  export-excellon-drill (and twins) collapse into `--include` scopes of
  this verb family; keep their bodies internally, hide them from the
  public surface.
- **(4) MCP / AI tool:** `project_export_manufacturing_set` /
  `project_validate_manufacturing_set` /
  `project_compare_manufacturing_set` /
  `project_manifest_manufacturing_set` /
  `project_inspect_manufacturing_set` (CLI-bridged, EXIST). The
  per-domain `project_export_bom/pnp/gerber_set/excellon_drill` MCP
  tools are dropped from the public surface in favor of `--include`.
- **(5) AI query / context needed:** `model_revision`, output-job /
  variant selection, output dir, include-scope. The agent treats the
  returned manifest (kind, filename, content hash) as the equivalence
  record and does **not** re-derive files. Drill context reads via the
  shared query: pad/via drill sizes and plated/non-plated class. BOM/PnP
  context reads `ComponentInstance` + variant fitted state.
- **(6) Validating checks:** `validate-` / `compare-manufacturing-set`
  re-render from a shared manufacturing projection and assert byte/semantic
  equality (`command_project_manufacturing.rs`). This **is** the projection ==
  export oracle for the current report/manifest/inspect/validate/compare
  readers, and export now drives family selection and Gerber output from the
  same manufacturing projection object.
  **CRITICAL GAP carried in:**
  copper validation currently passes even on dishonest zone copper (see
  item 8).
- **(7) Proof slice:** Export the manufacturing set for `datum-test` to
  a tmp dir; run validate- and compare-manufacturing-set; assert
  `matched_count == expected_count` and `missing == mismatched ==`
  `extra == 0`. Drift slice: mutate one component value via `commit()`,
  then compare shows exactly one drift row keyed by `ComponentInstance`
  (not reference string). PnP slice: move one component via `commit()`,
  compare shows one position drift. ZoneFill slice: a board with an
  unfilled zone must emit **no** copper region and a hard finding.
- **(8) Explicitly not-supported-yet:**
  1. **Run-evidence unification is still partial.**
     Generic multi-scope `artifact generate --output-job <uuid>` now suppresses
     per-artifact run persistence and records one aggregate `OutputJobRun` for
     the logical command, with per-artifact details in the artifact report and
     run log.
     Direct/domain export commands still own their current scoped run evidence,
     so the final projection layer should converge on one shared T0
     manufacturing execution/evidence path. Artifact inspection no longer hides
     linked run evidence: `datum-eda artifact list/show` now reports both ad hoc
     `ArtifactRun` history and artifact-linked `OutputJobRun` history, and
     direct Gerber/manufacturing export reports now include the persisted
     `output_job_run_path` whenever they create an `OutputJobRun`.
     `artifact_generate_v1.generated[]` entries now also carry normalized
     top-level `output_job_run`, `output_job_run_path`, `artifact_run`, and
     `artifact_run_path` fields across all artifact families, instead of
     requiring clients to parse each nested family report first.
  2. **BOM/PnP ComponentInstance identity is first-slice only.**
     `command_project_inventory.rs` now emits `component_instance_uuid` and
     keys compare/drift by ComponentInstance when present, with package UUID
     fallback for board-only legacy rows. Direct BOM/PnP export, validate, and
     compare now accept variant context and filter expected rows through the
     resolver-derived fitted-state population; manufacturing-set export,
     validate, and compare pass `--variant` through to those BOM/PnP rows.
     OutputJob create/update/run stores and honors variant context for
     manufacturing-set BOM/PnP rows and persists the variant on ArtifactMetadata.
     Assembly population policy and richer supply columns remain pending.
  4. **ZoneFill HONESTY SUBSTRATE LANDED.** Native copper export no
     longer treats an authored zone boundary as filled copper: resolver-
     derived `ZoneFill{Unfilled}` records produce hard findings and
     unfilled zones are withheld from G36 copper output. `datum-eda check
     fill-zones` can persist `Filled` evidence for closed, non-degenerate,
     no-thermal zones on otherwise empty boards, and persists `Unsupported`
     evidence for cases requiring real pour solving. Remaining work is the
     real solver/projection side: clearance subtraction, antipads, thermals,
     obstacle handling, multi-island decomposition, and richer provenance.
  5. **Drill gaps at baseline.** No separate plated/non-plated files, no route/slot
     (G85), no board-edge cutouts; the legacy `drill.csv` is a redundant
     second format alongside `.drl`.
  6. **Assembly/supply gaps.** No MPN/supply columns, no top/bottom PnP
     split, no fiducial flags (deferred per Standards Audit Batch 1).

### Tool 3 — `panel` projection (deferred future peer; panelization isolation)

Listed so it is not mistaken for a current tool. Recommend deferring to
M8 unless the owner pulls it forward.

- **(1) Manual UI action:** User defines a panel (step-and-repeat board
  array + rails, tabs/mouse-bites, V-scores, panel fiducials, tooling
  holes, coupons, labels) and generates panel-level outputs. Panel
  features are authored panel state; panel outputs reuse the
  manufacturing-set projection under a panel context.
- **(2) Operation it emits:** Panel-feature edits are authored panel
  state via `commit()`ed `OperationBatch{CreatePanel | AddRail | AddTab`
  `| ...}`; they MUST NOT mutate source board geometry. Panel outputs
  are derived projections like the board set — they reuse the
  manufacturing-set projection verb, not a parallel export pipeline.
- **(3) CLI command:** NOT YET (defer to M8 unless owner pulls forward):
  `datum-eda project panel {create|add-rail|add-tab|...}` and
  `export-manufacturing-set --panel <name>` — panel as a context flag on
  the same export verb, not a new export-panel-set tool.
- **(4) MCP / AI tool:** NOT YET: `project_panel_*` (the mutations) plus
  reuse `project_export_manufacturing_set --panel`.
- **(5) AI query / context needed:** source board outline + size, panel
  constraints, `model_revision`; the agent must never write panel
  features back into the board shard.
- **(6) Validating checks:** Panelization-isolation drift gate — board
  shard bytes unchanged after panel ops; panel outputs validate via the
  same per-layer oracle scaled by step-and-repeat.
- **(7) Proof slice:** (future) Build a 2x2 panel of `datum-test`,
  export panel gerber/drill via `export-manufacturing-set --panel`,
  assert the source `datum-test` board shards are byte-identical
  pre/post.
- **(8) Explicitly not-supported-yet:** Entirely unimplemented — no
  panel object, no step-and-repeat, no rails/tabs/V-scores/coupons
  anywhere in the engine or CLI. Recommend deferring to M8.

## Minimal-Set Recommendation

**Three surfaces total, down from nine.**

1. `output-job` upsert/list — the **only** mutation, on `commit()` +
   journal.
2. `manufacturing-set` projection — **one** export verb whose included
   artifacts are an `--include` parameter (gerber-set, drill, bom, pnp),
   plus its validate/compare/manifest/inspect oracle verbs reading **one
   T0 projection**.
3. `panel` — a deferred future peer that reuses (2) under a `--panel`
   context, not a parallel pipeline.

This is the consistent expression of the matrix's own lean intent: the
exploratory matrix argued fan-out-by-scope yet still listed gerber-set /
drill / bom / pnp / manufacturing-set / manifest / inspect as five-to-
seven surviving tools — that contradiction is the defect removed here.
Real-world proof: Altium OutJob and KiCad jobset both expose one
generate action over a saved config, not N per-format export commands.
The three real engineering adds remain unchanged and are not new tools:
OutputJob authored state, Artifact traceability metadata, and
ZoneFill-honest copper.

## Omitted / Redundant Tools

- **export-gerber-set / export-bom / export-pnp / export-excellon-drill
  as distinct top-level export tools** (and their validate/compare/
  inspect twins). `export-manufacturing-set` already composes all of
  them (`command_project_manufacturing.rs:export_native_project_`
  `manufacturing_set`). A user wanting only gerbers passes
  `--include gerber-set`, not a second command — exactly KiCad jobset /
  Altium OutJob. Collapsing removes ~16 redundant public surfaces (4
  export + their validate/compare/inspect). Keep bodies internally; hide
  from the public surface.

- **manifest-manufacturing-set + inspect-manufacturing-set +
  report-manufacturing as distinct tools.** These are the same
  projection oracle as validate/compare (expected vs present:
  matched/missing/extra) over one projection. They are *verbs* of the
  manufacturing-set surface, not separate tools. `report-manufacturing`
  additionally recomputes the plan independently (it calls
  `plan_native_project_gerber_export` again, as do manifest and export —
  confirmed: three call sites in `command_project_manufacturing.rs`,
  `command_project_gerber_plan.rs`, `command_project_surface.rs`), so
  two-plus recompute paths risk projection divergence and violate
  projection == export equivalence. Fold report's counts into manifest
  as a header, all driven by one T0 projection.

- **18 per-layer single-file gerber export/validate/compare
  subcommands** (`ExportGerberCopperLayer` / `Soldermask` / `Paste` /
  `Silkscreen` / `Mechanical` / `Outline` + validate/compare twins,
  `cli_args_project_commands.rs`). These are the gerber-set pipeline
  scoped to one layer; they exist as golden-test fixtures, not
  user-facing tools, and the set verb already iterates them internally
  (`command_project_gerber_plan.rs:export_native_project_gerber_set`).
  Express as `export-manufacturing-set --include gerber-set --layer`
  `<id> --kind copper` if ever needed publicly. Keep internally for
  tests, omit from the public surface.

- **export-drill (legacy CSV drill:** `ExportDrill` / `ValidateDrill` /
  `CompareDrill` / `InspectDrill`, `command_exec_drill.rs`). Two drill
  formats for the same via data. Excellon (`.drl`) is the fab-accepted
  NC format; the CSV duplicates the via inventory already queryable via
  the shared `datum-eda query`. Demote CSV to a `--format csv` flag on the
  drill scope if ever needed; remove the 4 standalone CSV-drill tools.

- **compare-gerber-export-plan (plan-vs-plan diff).** Plan-to-plan
  comparison is a regression/test utility, not a manufacturing workflow.
  The user-facing equivalence question is artifact-vs-projection
  (validate/compare-manufacturing-set). Keep as an internal harness
  check, omit from the lean catalog.

- **export-panel-set as a separate export pipeline.** A second export
  verb for panel outputs would duplicate the board projection machinery
  and create a second projection == export oracle to keep in sync. Panel
  is a context (`--panel`) on the one manufacturing-set export verb;
  only the panel-feature mutations are new. Avoids a parallel pipeline
  before it is even built.

## Shared Surface

This contract adds only the domain-specific authored production operation
create/set/delete variants for `PanelProjection`, `ManufacturingPlan`, and
`OutputJob`, plus the manufacturing `aiQueryContext`. It does **not**
redefine the seven shared operations. See
`docs/contracts/AI_CLI_MCP_TOOL_SURFACE.md` for the single
definitions of:

- **Session/Context** (`DatumToolSession` + `DatumContextEnvelope`) —
  this domain consumes the envelope and refreshes before propose/apply;
  it mints no session of its own.
- **Query** (`DatumQueryTool`) — manufacturing reads fold in as the
  `manufacturing.query_projection` and `artifacts.query` families; this
  domain adds no new read tool.
- **Check** (`DatumCheckTool`) — the manufacturing/process check domain
  and the ZoneFill-honesty finding are profiles/findings of the shared
  check surface, not domain checks.
- **Propose** (`DatumProposalTool`) — the default path for terminal-launched
  agents, AI tools, scripted/bulk OutputJob edits, and production panel/plan
  edits. The current CLI/MCP surface exposes canonical
  `datum-eda proposal create|update|delete-output-job`,
  `create|update|delete-manufacturing-plan`, and
  `create|update|delete-panel-projection` commands plus matching
  `datum.proposal.*` MCP aliases; those builders persist draft proposals and do
  not mutate authored production shards until accepted and applied.
- **Commit** (`DatumCommitTool`) — the **only** mutation gateway;
  direct manual OutputJob/panel/plan edits and accepted production proposals
  are typed `OperationBatch` writes through it.
  Any per-domain manufacturing save/write path is a forbidden private
  writer.
- **Artifact** (`DatumArtifactTool`) — the manufacturing-set projection
  IS this surface scoped to fabrication/assembly outputs; `--include`
  scope, `--panel` context, the one T0 projection oracle, artifact
  traceability metadata, `ComponentInstance`-keyed BOM/PnP, and ZoneFill
  honesty are all defined there.
- **Journal + Undo/Redo** (`DatumJournalTool`) — OutputJob transactions
  participate in the global journal; this domain ships no private undo.

## Proof Slice & Fixture

**Fixture:** `datum-test` at
`~/Documents/kicad_projects/Datum-eda/datum-test/` (`datum-test.kicad_pcb`
+ `.kicad_sch` + `.kicad_pro`) — the canonical M7 regression fixture.
Import to a native project root, then run the manufacturing proof
slices.

**Proof slices (in dependency order):**

1. *OutputJob journal slice* (Tool 1): create job, commit, undo, redo;
   assert a `TransactionRecord` per step and byte-unchanged base board
   shards.
2. *Set equivalence slice* (Tool 2): export to tmp dir; validate- and
   compare-manufacturing-set; assert `matched == expected` and
   `missing == mismatched == extra == 0`.
3. *BOM drift slice*: mutate one component value via `commit()`; compare
   shows exactly one drift row keyed by `ComponentInstance`.
4. *PnP drift slice*: move one component via `commit()`; compare shows
   one position drift.
5. *ZoneFill-honesty slice*: an unfilled zone must emit **no** copper
   region and a hard finding (exercises `copper.rs` ~176-202).

**Fixture note:** `datum-test.kicad_pcb` contains **zero zones**
(verified — grep for `zone` returns 0 matches), so ZoneFill-honesty
coverage is locked by native project fixtures rather than that imported
fixture. A zone-bearing imported fixture is still useful for import-path
coverage, but the native substrate behavior is now testable without
fabricating a KiCad zone.

## Not-Yet-Supported

- `OutputJob` authored state exists for Gerber-set compatibility jobs;
  full include/delete UI coverage remains pending.
- Artifact traceability metadata — `ManufacturingArtifactView` is
  `kind` + `output_path` only.
- Single logical run evidence across all generated artifact families remains
  incomplete, though artifact inspection now shows both ad hoc `ArtifactRun`
  and linked `OutputJobRun` evidence;
  `--output-job`, exact-name `--job`, and `--include` scoping exist for the
  current compatibility surface.
- Richer
  assembly population policy. Direct BOM/PnP rows now include
  `component_instance_uuid`, compare by ComponentInstance identity when
  present, fall back to package UUID for board-only legacy rows, and can filter
  expected rows by a selected variant's fitted population; manufacturing-set
  export/validate/compare and OutputJob create/update/run now pass variant
  context through to BOM/PnP and generated ArtifactMetadata.
- ZoneFill generated projection — honest `Unfilled` gating, bounded same-net
  `Filled` evidence, and one rectangular foreign pad/via cutout with positive
  netclass clearance exist; `fill_zones` persistence is now journaled
  generated evidence. General pour solving for obstacles, thermals, antipads,
  arbitrary clearance subtraction, and richer fill provenance remain pending.
- Drill at baseline (see the source-classified drill decision below): plated/non-plated separation, route/slot (G85), board-edge
  cutouts; legacy `drill.csv` is a redundant second format.
- Assembly extras: MPN/supply columns, top/bottom PnP split, fiducial
  flags (deferred per Standards Audit Batch 1).
- Panelization: no panel object, step-and-repeat, rails/tabs/V-scores/
  coupons (deferred to M8).
- Daemon dispatch: manufacturing/gerber/drill are CLI-bridged only
  (confirmed — no entries in `crates/engine-daemon/src/dispatch.rs`).

## Open Owner Questions

1. **OutputJob first-slice scope:** a single default job (all artifacts)
   for M7, or named multi-job ("fab" vs "assembly") from the start?
   Determines whether `--job` is needed in the first cut.
2. **Artifact traceability format:** minimum required metadata fields
   (`model_revision` + output-job-id + variant + generator-version +
   per-file content-hash) and where the manifest lives (sidecar JSON in
   the output dir vs a journaled artifact record)?
3. **ZoneFill projection path:** `fill_zones` now records bounded same-net
   `Filled` evidence, one rectangular foreign pad/via cutout, and explicit
   `Unsupported` projection/provenance evidence for harder cases; decide when
   the real copper-fill solver enters scope. A zone-bearing `datum-test`
   variant remains useful for imported-design coverage, but native unfilled-zone
   export/check honesty is already covered.
4. **T0 unification:** unify report/manifest/export onto one T0
   projection now (removes the triple-recompute divergence risk), or
   accept the current triple-recompute until panelization forces it?
7. **Panelization:** defer entirely to M8, or land a minimal panel
   object + isolation drift gate during M7 manufacturing work?
8. **Daemon routing:** should manufacturing export ever route through
   the daemon (CLI-bridged only today, no `dispatch.rs` entries), or is
   CLI-bridged projection the intended permanent architecture for
   read-only outputs?


## Source-classified drill output

Question 6 was resolved on 2026-11-21 under the standing PM059 delegation in
`dat-remaining-footprint-coverage-qqq9`. For source-classified footprints, the
manufacturing set declares separate NC artifacts for plated and non-plated
holes. Each artifact identifies its plating class in the inventory and in the
file. Holes of equal diameter keep their own class and placed coordinates.
A single-file command must select one class or refuse a mixed projection
before writing. Unknown source plating withholds the affected classified output and identifies
the source hole in the finding. Legacy supported cases retain their existing
behavior. Every supported slot retains its identity, endpoints and cutter
diameter. An unsupported slot withholds the affected output and identifies the
source feature in the finding.
The decision sets the contract for the catalog repair. Qualification remains open.

## Authored Track arc output policy — PM054 C07

The owner-ratified zero-intentional-deviation policy permits exact certified
output on the existing 1 nm grid. The manufacturing owner derives primitive,
endpoint/sweep and occupied-deviation witnesses from exact authored geometry,
with source identity and relevant width/clearance/topology checks. Nonzero or
uncertified output refuses before replacing artifacts; never substitute chords.
Format conformance and error observations do not allocate fabrication tolerance.

Positive rational-center CAM/T04 remains open in `dat-rational-center-cam-ir1t`;
safe refusal does not satisfy it. By explicit prerequisite-scope amendment it
does not block read-only S5A selection/inspection. This is not full manufacturing
acceptance and does not defer any selection-critical current-fill, geometry,
identity, membership, lifetime or non-mutation obligation. See PM054 and the
current S5A derived-authority plan for the controlling disposition and proof pins.

## PM057 independent documentation graphics integration

The existing silkscreen and mechanical export/validate/compare owners consume
profile-4 BoardGraphic sources alongside historical text and component geometry.
Exact line/open-polyline strokes, certified three-point arcs, rectangles, integer
circles and polygon rings are supported. Circle holes use transparent apertures;
polygon holes use outline macros rather than union-only region contours or
image-plane clearing. Existing translation-only panel output reuses definitions
and translates flash/path positions while retaining relative arc centres.

The exact subset reader, inspection counts, semantic comparison and artifact
preview metadata carry these shapes and voids through. Export renders the complete
selected layer before replacing a file. Invalid/out-of-range/nonrobust geometry
and uncertified rational centres refuse with the source UUID and explicit pending
obligation. Refusal is preservation evidence, not a mandatory positive. CAM/T04,
zero intentional deviation, full native proof and independent review remain.
No dependency, tool taxonomy, new panel mechanism or tolerance is introduced.

### PM057 placed-Pad source consumption

Native bound component-Pads reuse the journal-owned frozen-geometry projection
for copper/mask consumer contexts. Per-placement IDs, placement translation,
quarter-turn rotation, side reflection and declared copper span are preserved;
unbound historical consumers retain their existing behavior. Copper rectangular
apertures swap dimensions exactly for quarter turns. Copper flashes for
validated source-bound oval and rounded rectangular pads use the existing exact
aperture kernel with the once-transformed physical centre, dimensions, layer,
cardinal pose and copper radius, including a representable fractional radius.
Mask and paste margins apply only to their own openings. Inspection, validation
and semantic comparison retain the flash as a land and distinguish different
radii, capsules and square corners even when width and height match. A missing
or malformed radius, an unrepresentable radius or dimension, a nonpositive
dimension, or an unsupported pose causes refusal with the source pad identity
before any artifact is published or an output job changes. Set preflight covers every planned copper
layer. PM054 Track arc admission continues to use its existing witnesses. Unsupported local-point or
rectangular output rotation refuses before replacing the artifact, rather than
using unrotated or rounded geometry. Focused positive copper correspondence and
non-mutation proof do not certify absent mask/paste policy, arbitrary rotations,
rational-centre CAM/T04 or full manufacturing acceptance. Those remain explicit
obligations under their owning contracts and C04/C05/C06 boundaries.

### PM061 effective mask/paste consumption

A qualified polygon land exports one Gerber region per reached copper layer and one per enabled zero-resize process opening. Retain each pad or opening occurrence when other contours coincide. Inspection and comparison must detect a vertex change that preserves overall bounds. A process request outside the qualified offset domain must identify the affected source before publishing output.

For a bound source-precision rounded rectangle, export and compare the validated physical copper corner and each independently resolved process corner using its actual radius, face, centre, dimensions and orientation. A change to a radius alone changes the aperture signature. PM061 defines the qualified source conversion and refusal conditions.

The following records the delivered baseline. The ratified [catalog fidelity amendment](../decisions/PRODUCT_MECHANICS_061_EFFECTIVE_PADSTACK_PROCESS_GEOMETRY.md#catalog-fidelity-amendment-qqq9) extends the contract to source per-edge overrides, exact rounded flashes and physically independent stencil windows. Placement freezes their geometry and face, and CAM must preserve each supported opening or identify the feature preventing output before publication. Delivery evidence for those extensions is tracked separately under qqq9.

Explicit capability selects typed physical-face associations; historical boards
retain their existing nominal-aperture export behavior. Bound component Pads
consume frozen process snapshots; source-preserved Pads consume explicit authored
membership and used dimensions/margins/ratio. Integer-nanometre circles and
quarter-turn rectangles use exact effective dimensions and centres. For library
lands with explicit rectangular offset geometry, write the frozen mask radius as
an aperture parameter. Count this flash as a land. Independently drawn mask and
paste openings carry their own face, source identity and feature count.
The Gerber adapter preserves representable fractional corner radii in its decimal aperture parameters. Coordinates and dimensions outside the supported exact representation refuse with source identity before publication.
Gerber-set process preflight resolves all planned mask/paste adapters before set
artifact or journal mutation; this is not general I/O or concurrency atomicity.
Unknown standards basis remains separately reported and supplies no fabricated
standards values or certification. PM058 rational-centre CAM and broader
manufacturing qualification remain open.


## Shared library asset specification target

[PM066](../decisions/PRODUCT_MECHANICS_066_SHARED_ENGINEERING_LIBRARY.md) and
[SHARED_LIBRARY_ASSET_SPEC](../../specs/SHARED_LIBRARY_ASSET_SPEC.md), SL-020–024
and SL-040–043, extend the target manufacturing basis with the exact acquired
library closure and applicable checks/dispositions. CAM publication may not pass
blocking findings or stale/unsupported process geometry. Preserve existing
OutputJob/projection authority, PM061 rules and optional formal project release;
this adds no mandatory Revision UI. Warning/deviation policy is explicit, and
unknown standards basis alone is not a new universal blocker. Output manifests
trace the matched design/library/rule/process snapshot; changes invalidate affected
checks before publication. This target is not current CAM qualification evidence.
