# PCB Layout Tool Contract

Status: draft implementation-spec 2026-06-19; derived from ratified
PRODUCT_MECHANICS 000-012

> Current selection and delivery boundary: [PM026](../decisions/PRODUCT_MECHANICS_026_SELECTION_IDENTITY.md)
> owns typed selection identity, same-identity/related projections and S5A
> read-only acquisition/inspection. The authoring tools and later batch mutation
> obligations below do not authorize S5A editing. Exact engine transaction types
> belong to [ENGINE_SPEC §0.8](../../specs/ENGINE_SPEC.md#08-operations-proposals-transactions-and-commit);
> persistence belongs to [NATIVE_FORMAT_SPEC](../../specs/NATIVE_FORMAT_SPEC.md#5-file-ownership).
> Dated code counts and open questions below are their recorded audit context;
> current implementation coverage is tracked separately in PROGRESS.

The bounded Route/Zone configuration targets below refine the dated tool audit;
historical missing-operation lists do not override them. Engine and shared-draft
support is recorded under `dat-practical-pcb-design-3qbp`; the reviewed visual
study does not establish delivery of native Route/Zone GUI controls.

For a footprint-local polygon terminal, preserve its electrical anchor through placement, flip and rotation. Contact with traces, pads, vias and zones depends on the occupied polygon and reached layers. Unsupported poses and clearance interactions must report the source that prevents a determination.


## Placed solder mask and stencil paste

Enabling a mask or paste layer displays the resolved openings assigned to that
physical face. Follow the padstack view in Library Study L-D. Draw copper solid,
solder-mask openings with a dashed outline, and stencil-paste openings with a
diagonal hatch clipped to the aperture. Keep copper legible when the layers
overlap. Each layer can be inspected alone. Rotation, reflection and a change
of board face carry the aperture geometry and layer assignment with the pad.

Top Copper uses the Rendering Book’s red (`#C83A34`) for its layer swatch,
lands, tracks and copper fills. Use the same red for copper lands in the
prototype studies so the teal mask outline and gray paste hatch remain
distinguishable over the land at working zoom. Other copper layers retain their assigned
colors so that the visible routing face remains distinguishable.

At close zoom use the proportions of the L-D by-layer pad illustration.
For the illustrated mask opening the outline is 2 units wide, with a 6-unit
dash and a 3-unit gap across a 40-unit opening height. For the 30-unit-high
paste illustration the diagonal pattern repeats every 6 units and is bounded
by a fine, continuous line following the aperture perimeter. Use that shape
for rounded and polygonal openings too. Keep the copper visible through the
hatching and the mask distinguishable when both openings coincide. The pattern
weight and spacing are display attributes. Draw each aperture edge at its
resolved position, including for expanded mask and reduced paste.

On ordinary first open, a placed pad with inherited sizing displays its
openings immediately when the board supplies the applicable sizing inputs and
the footprint source establishes layer membership. A saved zero clearance is
a usable input. Show the openings on their respective enabled layers before
selection, process review or format adoption. Previously approved placement
geometry takes precedence. Hiding and restoring either layer changes only the
view. Verify this starting with the original amplifier board on a private copy,
without changing its project history or library payloads.

When a placed opening is unresolved, identify the affected pads, process and
missing input in the PCB editor. Distinguish an explicitly suppressed opening
from one awaiting a decision. Let the designer select or declare a project
process, inspect proposed mask and paste dimensions and face assignments, and
cancel or apply the reviewed changes. Use the exact source and board layer
associations, including for historical placements. Preserve shared library
revisions and unrelated board geometry. Opening the board, toggling a layer,
previewing or cancelling must leave project history unchanged.

PM061 governs aperture dimensions, process provenance, board capability adoption
and frozen placement updates. A claim of IPC conformity needs the applicable
standard, revision, rule and supporting measurements. Record a fabricator or
designer rule under its actual source. The illustrated clearances in L-D are
synthetic. Missing source margins or an enabled layer supply no sizing rule.

For acceptance, open the amplifier with its inherited, unresolved padstacks.
Review a declared test process on a private copy. Verify independently that the
displayed widths, heights and faces agree with the accepted process data for
all affected pads. Toggle each process layer, then both with copper visible.
Check Cancel, the reviewed edit's Undo/Redo, and the saved board after reopen.
A separately disclosed forward-only capability adoption retains PM061 semantics.

## Driven by

- `docs/decisions/PRODUCT_MECHANICS_000..012` (ratified product mechanics)
- `docs/audits/scope-integration/DATUM_PRODUCT_MECHANICS_IMPLEMENTATION_READINESS_AUDIT.md`
  (ratified vocabulary, invariants, acceptance checklist)
- `docs/contracts/AI_CLI_MCP_TOOL_SURFACE.md` (the seven shared
  operations: session/context, query, check, proposal, commit, artifact,
  journal — referenced, never restated here)

## Purpose & Scope

This contract specifies the concrete, minimal PCB-layout authoring tool
set for Datum EDA across the three isomorphic surfaces (manual UI / CLI /
MCP-AI). It covers physical board authoring: component placement and
transform, track and via authoring, zone boundaries and the separate
explicit fill, keepouts, board outline, layer stackup, design rules and
net-class assignment, object inspection/edit, and DRC.

It is an implementation-spec, not product philosophy. Every tool is
mapped to the eight questions: manual UI action, the typed Operation it
emits, CLI command, MCP/AI tool, AI query/context needed, validating
checks, proof slice, and what is explicitly not-supported-yet.

Out of scope here (owned elsewhere): schematic authoring, library/pool
authoring, manufacturing artifact generation, rule-engine internals, and
the automated routing kernel (`crates/engine/src/board/route_surface.rs`
plus 60+ `route_path_candidate_*.rs`). The route-proposal kernel is
referenced as an AI context source for track authoring, not duplicated.

The single load-bearing requirement of this domain is NOT a new tool. It
is collapsing the two divergent write paths into one `commit()`/journal
primitive. Imported-board mutations already journal correctly; native
board authoring bypasses `commit()` across 112 call sites in 8 CLI files.
Retiring those private writers so each CLI verb emits a typed Operation
is the foundational PCB-domain slice — the audit forbids private writers
(audit lines 60-61, 129-132, 344-346).

## Reference-Tool Survey

Surveyed for what is load-bearing vs ceremony in the physical-layout
domain. The lean rationale follows each.

- **Altium Designer (primary reference).** Place Component / Pad / Track
  / Via / Polygon Pour / Region / Keepout / Dimension; Interactive
  Routing (PNS) with width and via taken from rules; Diff-Pair Routing;
  Move / Rotate (Space) / Flip to back (L); the Align toolbar (left /
  right / top / bottom / h-space / v-space); Repour Selected/All
  (Shift+B); Board Shape redefine; Layer Stack Manager; PCB Rules &
  Constraints Editor; the PCB Inspector for multi-object shared-property
  edit including the Locked toggle; selection filters; Design > Run DRC
  online and batch.
  - Lean read: the Align toolbar is one logical operation with a mode,
    not eight tools. Repour is an explicit derived-state refresh, never
    authored copper. Locked is an Inspector checkbox, never a verb.
    Selection filters are consumer state, never a mutation. These map
    directly onto Datum's batch-op, ZoneFill-honesty, property-edit, and
    selection-is-not-an-operation invariants.

- **KiCad 7/8.** Place Footprint; Route Tracks (X) / Diff-Pair (6); Add
  Via (V) mid-route; Draw Filled Zone (Ctrl+Shift+Z) authoring a boundary
  + Fill All Zones (B) as a DISTINCT explicit step (unfilled zones warn);
  Add Keepout / Rule Area as a separate polygon kind; Board Setup
  (stackup + design rules + net classes as one config surface);
  align/distribute submenu; F to flip to back (mirrors pads); Properties
  panel inspector (lock is a checkbox); Run DRC.
  - Lean read: KiCad is the cleanest precedent for ZoneFill honesty —
    boundary authoring and fill are separate user actions, and an
    unfilled zone visibly warns. Datum adopts this split exactly:
    `author_zone` writes boundary only; `fill_zones` regenerates derived
    copper. Keepout is a distinct polygon kind with no net and no fill.

- **OrCAD / Allegro PCB Editor.** place / move / spin / mirror; Add
  Connect interactive plus slide; Add Via; Shape Add with Global Dynamic
  fill (dynamic vs static shapes); Constraint Manager; online and batch
  DRC.
  - Lean read: Allegro's dynamic-vs-static shape distinction is the
    direct industry analog of derived ZoneFill vs authored boundary. It
    confirms that fill regeneration is a derived recompute, not a source
    edit.

- **Horizon EDA.** place package; interactive route tool with via; draw
  polygon plus an explicit update-all-planes fill step; board setup
  rules; net-class editor; every mutation is a document action on one
  undo stack.
  - Lean read: Horizon is the closest open analog to Datum's
    operation/commit/journal model — one undo stack, every edit a typed
    document action, fill an explicit separate step. It validates that a
    single journaled commit path with one global undo cursor is the
    correct shape, not a per-domain undo.

Net survey conclusion: all four reference tools converge on (1) one
align/distribute operation parameterized by mode, (2) explicit
fill-as-separate-step with honest unfilled state, (3) lock as a property
not a verb, (4) selection as non-journaled consumer state, and (5) one
undo stack. Datum's lean set follows this convergence and omits the
catalog bloat (per-direction align tools, per-scope repour tools,
per-field property tools) that the reference UIs spell as buttons but
implement as single parameterized operations.

## Current-Engine Grounding

Two divergent write paths exist; collapsing them is the load-bearing
work.

**(A) Imported-board mutations correctly journal** through Engine +
`TransactionRecord` + undo/redo:
- `crates/engine/src/api/write_ops/basic_mutations.rs` — `delete_track`,
  `delete_via`, `delete_component`, `move_component`, `rotate_component`,
  `set_value`, `set_reference`.
- `crates/engine/src/api/write_ops/assign_package_rule.rs:194/272` —
  `set_net_class`, `set_design_rule`, `set_package`.
- `crates/engine/src/api/write_ops/component_replacements.rs`.
- Undo/redo: `crates/engine/src/api/write_ops/undo_redo/{undo.rs,redo.rs}`.
- Daemon bridges these (verified) in
  `crates/engine-daemon/src/dispatch.rs`: `delete_track`, `delete_via`,
  `delete_component`, `move_component`, `rotate_component`, `set_value`,
  `set_reference`, `set_package`, `set_package_with_part`,
  `set_net_class`, `set_design_rule`, `run_drc`, plus `undo`/`redo`
  (dispatch.rs:272/276).
- MCP catalog: `mcp-server/tools_catalog_data.py`.

**(B) Native board authoring BYPASSES `commit()`/journal** across 112
call sites in 8 files (grep-verified), all via
`load_native_project(root)` → mutate JSON → `write_canonical_json`:
- `command_project_board_layout.rs` (board text, keepout, outline,
  stackup; 9 write sites)
- `command_project_board_routing_net.rs` (`draw_track:91`,
  `place_zone:124`, `place_via:159`; 10 write sites)
- `command_project_board_pad.rs` (5)
- `command_project_board_component_layer.rs` now routes side changes
  through `Operation::SetComponentSide`; older raw layer-field claims are
  retired.
- `command_project_board_component_reference.rs` (2)
- `command_project_board_component_value.rs` (2)
- `command_project_board_component_mutations.rs` (locked; 8)
- `command_project_board_netclass_dimension.rs` (dimensions; 6)

This is the private-writer migration defect the readiness audit forbids.

**Board model:** `crates/engine/src/board/board_types.rs` —
`PlacedPackage.layer` (side) at `:17`, `PlacedPackage.locked` at `:18`;
`Track` (`:22`), `Via` (`:32`), `Zone` (`:43`), `Keepout` (`:74`),
`Dimension` (`:82`), `BoardText` (`:92`) types.

**DRC:** `crates/engine/src/drc/mod.rs`; daemon `run_drc` (dispatch.rs:455)
runs `Connectivity, ClearanceCopper, TrackWidth, ViaHole, ViaAnnularRing,
SilkClearance, ProcessAperture`. The rule set is hard-coded in dispatch,
not a CheckProfile parameter (a shared-surface gap).

**Routing kernel:** `crates/engine/src/board/route_surface.rs` plus 60+
`route_path_candidate_*.rs`; proposal export/apply/review in the MCP
catalog. Used here as AI context only.

**NO Operation enum exists** (per-method `TransactionRecord` pattern).
CURRENTLY ABSENT from the engine/commit layer:
- `fill_zone` / `fill_zones` command — the bounded filler exists. The
  generated-evidence shard substrate exists, and the CLI/MCP producer can
  persist `Filled` records for closed, non-degenerate, no-thermal zones whose
  intersecting board pads/tracks/vias are on the same net, plus rectangular
  foreign pad/via/orthogonal-track cutouts when every inflated obstacle is
  strictly contained by a rectangular zone, obstacles do not overlap or touch,
  and positive netclass clearance is known. Non-orthogonal different-net
  tracks, overlapping/touching obstacles, unresolved component pads, keepouts,
  general
  clearance solving, antipads, thermals, or arbitrary obstacle subtraction
  remain honest `Unsupported` records.
  The honesty substrate does exist: resolver-derived
  `ZoneFill{Unfilled}` records, zone-fill query/check findings, and
  copper export gating are implemented.
- `set_locked` op — only a native write.
- align / distribute — none.
- board-outline / stackup / text / dimension through `commit()` — none.
- CLI undo/redo exposure — engine `undo()`/`redo()` exist and are
  daemon-bridged, but are unexposed in `crates/cli/src/main_project.rs`
  (grep-confirmed empty).

## Tool Inventory

Thirteen surviving tools. Each is the irreducible PCB authoring verb. The
shared operations (session, query, check, proposal, commit, artifact,
journal) are referenced by name from `AI_CLI_MCP_TOOL_SURFACE.md` and not
restated; this inventory adds only the PCB-domain typed Operation variants
and the domain `aiQueryContext`.

All authoring tools here are **direct-commit class** (local, visible,
undoable, no hidden cross-domain/destructive/batch implication) unless a
field says otherwise. Every "Operation it emits" reduces to a typed
`OperationBatch` through the single `commit()` (DatumCommitTool). Every
read named below folds under DatumQueryTool (`datum-eda query pcb.*`); every
`run_drc` folds under DatumCheckTool (`datum-eda check run --domain drc`).

---

### 1. place_component

- **Manual UI action:** pick a footprint from the pool/library palette,
  click the board to drop at cursor, type ref/value inline. Local visible
  undoable → direct commit.
- **Operation emitted:** `PlaceComponent{ component_instance: Uuid,
  package_uuid, position, rotation, side }` → one `commit()` →
  `TransactionRecord`. The join is the `ComponentInstance` Uuid, never the
  reference designator.
- **CLI command:** current native-project surface is `datum-eda project
  place-board-component <root> --part <uuid> --package <uuid> --reference
  <ref> --value <value> --x-nm <nm> --y-nm <nm> --layer <layer-id>`, with
  side changes handled by `flip-board-component` /
  `set-board-component-layer`.
- **MCP/AI tool:** canonical `datum.pcb.place_component` is
  native-project scoped, requires explicit `path` plus part/package/ref/value
  and placement arguments, and dispatches through
  `datum-eda project place-board-component`.
- **AI query/context needed:** `model_revision`; available
  `package_uuid`s (DatumQueryTool `library.query` / existing
  `search_pool`/`get_package`); free board area; `ComponentInstance`
  whose derived relationship status is `PendingImplementation` and needs
  placement.
- **Validating checks:** `run_drc` courtyard/clearance after commit.
  For source artwork with an open courtyard, placement preserves the source
  identity and the two unjoined ends through rotation, flip, save, reopen
  and history. Board checks identify the placement, the physical face and
  the endpoint coordinates. A check that requires a closed courtyard reports
  unresolved clearance. Independent copper and drill checks may proceed.
  Acknowledging the finding leaves the physical boundary open. The
  board retains the three anchors, face, stroke identity and role of a source
  fabrication or courtyard arc whose circular geometry exceeds the exact
  arithmetic range. Board review and checks identify the affected placement.
  The affected artifact and any set that requires it refuse before publishing
  any file or mutating an output job. Each finding names the placement and
  source feature. Independently requested unaffected outputs may proceed with
  those findings. For a simple, nondegenerate x-monotone pour-only polygon
  strictly inside one axis-aligned rectangular island on its declared copper
  face, the solver subtracts the exact polygon without adding a margin. This
  requires verified separation from other obstacles and their clearances.
  Each source restriction flag retains its meaning. Unsupported combinations,
  touching boundaries and interacting obstacles refuse without a partial fill. The
  resolver relationship status flips `PendingImplementation` →
  `Implemented`.
- **Proof slice:** datum-test — place one of the 43 footprints at a known
  coord; assert a `TransactionRecord` in the journal, a `model_revision`
  bump, undo restores prior state, and board summary shows the new
  `PlacedPackage`.
- **Explicitly not-supported-yet:** pool-to-board materialization through
  `commit()` only partial (`main_tests_project_board_component_pool_
  materialization.rs` exists); the CLI place verb native-writes today and
  must be retired into the typed op.

---

### 2. move_rotate_flip_component

- **Manual UI action:** With a single unlocked footprint selected on the PCB,
  press R for one 90° clockwise turn about the footprint origin. Each press
  advances one quarter-turn. Four turns return the pads to their starting
  orientation. During Move, R turns the live preview at its current placement.
  A placement click applies translation and rotation as one undoable edit.
  Escape discards the preview. L/F targets a flip to the opposite side
  (mirrors pads). Local visible undoable → direct
  commit. Multi-select = one `OperationBatch`.
- **Placed Reference selected directly:** With PCB canvas focus, click the
  visible Reference of an unlocked footprint and press R. Each press turns
  that field 90° clockwise about its placed text anchor and keeps the field
  selected. Each turn is one undoable placement override. The footprint
  pose, pads, neighboring references and library definition retain their
  authored geometry. At each cardinal angle, both footprint rotation and
  field rotation use the same glyph shapes and weight as horizontal text.
  The hit area and selection outline follow the displayed orientation.
- **Operation emitted:** `MoveComponent` / `RotateComponent` /
  `SetComponentSide`. The first `SetComponentSide` substrate slice now
  journals package side changes, mirrors owned `pads` and persisted
  `component_pads` across the package origin on X, swaps side-sensitive
  pad layer arrays, mirrors pad rotation, and captures a same-kind inverse
  for undo. Multi-select batches as one `OperationBatch`.
- **CLI command:** current native-project surface is
  `datum-eda project move-board-component <root> --component <uuid> ...`,
  `datum-eda project rotate-board-component <root> --component <uuid>
  --rotation-deg <deg>`, and `datum-eda project flip-board-component <root>
  --component <uuid> --layer <layer-id>`. The older
  `set-board-component-layer` remains a compatibility spelling over the same
  `SetComponentSide` path.
- **MCP/AI tool:** legacy session tools `move_component`, `rotate_component`,
  and flat `flip_component` exist in daemon/MCP dispatch. Canonical
  `datum.pcb.move_component`, `datum.pcb.rotate_component`, and
  `datum.pcb.flip_component` are native-project scoped: they require an
  explicit `path` plus component/transform arguments and dispatch through
  `datum-eda project move-board-component`, `rotate-board-component`, and
  `flip-board-component`. The same canonical native-project family now also
  covers `datum.pcb.delete_component`, `set_component_reference`,
  `set_component_value`, `set_component_part`, `set_component_package`,
  `lock_component`, and `unlock_component` over the corresponding
  `datum-eda project ...board-component...` commands.
- **AI query/context needed:** current `PlacedPackage` position /
  rotation / side, locked flag, `model_revision`; overlap/collision
  context.
- **Validating checks:** `run_drc` courtyard/clearance; the
  placement-locked guard rejects move/flip on a locked package.
- **Proof slice:** datum-test — move then undo == identity; rotate
  90/270/0 round-trips pad geometry; flip moves the package to bottom and
  mirrors pad coords, undo restores byte-for-byte. For a directly selected
  Reference on the rotated footprint, verify four clockwise turns, a fixed
  anchor, and the saved orientation after Undo, Redo and reopening.
- **Explicitly not-supported-yet:** richer GUI flip UX and multi-select flip
  batching remain pending.

---

### 3. align_distribute

- **Manual UI action:** multi-select components, Align toolbar: left /
  right / top / bottom / hcenter / vcenter / distribute-h / distribute-v.
  Visible undoable bulk geometry → ONE `OperationBatch`, direct commit,
  one undo entry.
- **Operation emitted:** an `OperationBatch` of `MoveComponent` ops
  computed by the engine from the `{mode}` parameter → single `commit()`.
  NOT proposal-first (local, visible, reversible bulk geometry per the
  direct-commit class in `AI_CLI_MCP_TOOL_SURFACE.md`).
- **CLI command:** `datum-eda project board align --root <p> --uuids
  <u1,u2,...> --mode left|right|top|bottom|hcenter|vcenter|distribute-h|
  distribute-v`
- **MCP/AI tool:** `align_components` (gap) — a first-class AI batch tool.
- **AI query/context needed:** selected component positions/bboxes,
  `model_revision`; the agent supplies the set and the mode (the
  AI-leverageable batch input).
- **Validating checks:** `run_drc` after the batch; each resulting move
  respects the locked guard (locked members are skipped and reported in
  the batch result).
- **Proof slice:** datum-test — align 3 footprints left → all share
  min-x; ONE undo reverts all three; a locked member is skipped with a
  finding.
- **Explicitly not-supported-yet:** no engine align/distribute op
  (grep-confirmed). Must ship as ONE mode-parameterized batch, never 8
  tools.

---

### 4. draw_track / delete_track

- **Manual UI action:** X activates Route Track on the PCB canvas. Delete acts
  on an eligible selected track. Escape returns an armed PCB tool to Select,
  including after a refused pick. Start routing from a clicked Pad's resolved Net on the current
  conductive layer, then place waypoints and finish the chain. Show an applicable
  persisted preferred width when available; otherwise require explicit width.
  The bounded interaction uses Stop/refuse with persisted-clearance feedback;
  unavailable measurements and an undefined board outline remain explicit.
  Local visible undoable → direct commit per completed route as an
  `OperationBatch` of segments (+ vias).
- **Operation emitted:** `AddTrack{ net_id, layer, points[], width }`
  (+ `AddVia` on a layer change) as an `OperationBatch` → `commit()`.
  `DeleteTrack` already journals (`basic_mutations.rs`). `NetId` resolves
  via resolver connectivity, never by string.
- **CLI command:** current native-project surface is `datum-eda project
  draw-board-track <root> --net <uuid> --from-x-nm <nm> --from-y-nm <nm>
  --to-x-nm <nm> --to-y-nm <nm> --width-nm <nm> --layer <layer-id>`,
  `edit-board-track`, and `delete-board-track`.
- **MCP/AI tool:** canonical `datum.pcb.draw_track`, `edit_track`, and
  `delete_track` are native-project scoped, require explicit `path`, and
  dispatch through the matching `datum-eda project ...board-track` commands.
  AI typically uses the route-proposal kernel rather than freehand authoring.
- **AI query/context needed:** unrouted ratsnest (existing
  `get_unrouted` under DatumQueryTool `pcb.query`), pad anchor coords,
  active net-class width/clearance, layer stack, obstacles.
- **Validating checks:** `run_drc` `ClearanceCopper` + `TrackWidth`; net
  continuity vs ratsnest.
- **Proof slice:** datum-test — draw one track between two pads →
  `get_unrouted` drops by one; clearance DRC clean; `delete_track` + undo
  round-trips; the journal records the batch.
- **Bounded native GUI availability:** one current authored Track can be
  deleted through the shared Edit/Delete entry, Delete-key dispatch or Delete
  tool on a native Board. The typed `datum.pcb.delete_track` request uses the
  existing canonical builder; current project/view/source, model revision and
  explicit journal tip qualify the edit. Missing/stale request guards refuse;
  GUI capture also rejects pending, hidden, locked, grouped or unsupported
  targets. Native refusals do not execute terminal commands. Removing obsolete
  copper requires no complete current fill or connectivity conclusion and
  preserves every other authored object.
  Independently reviewed engine/daemon/protocol controls and a 62-step isolated
  ordinary debug App workflow cover two menu deletions, two Delete-tool canvas
  deletions, pending duplicate suppression, unsupported Footprint refusal, GUI
  routing of four replacement chains/six segments, explicit fill, fill history,
  a current persisted DRC result and Save/fresh App cold reopening. The native
  fixture uses public setup for project units and the accepted schematic net
  revision. The report has no Connectivity findings; this is not a general
  clean-DRC or physical/HUMAN, physical-X-key, release-GUI or full PCB claim.
  Other PCB deletion families and imported compatibility keep their own scope.
- **Explicitly not-supported-yet:** `add_track` has no `commit()` op
  (`routing_net.rs:91` native write). Push-and-shove and
  interactive-width-from-rules are out of scope (the kernel covers
  automated routing). Arcs are modeled as a per-segment attribute of
  `points[]`, not a separate primitive.

---

### 5. place_via / delete_via

- **Manual UI action:** V mid-route or standalone; padstack/drill from
  rules. Local undoable → direct commit (usually inside a track
  `OperationBatch`).
- **Operation emitted:** `AddVia{ net_id, position, from_layer, to_layer,
  diameter, drill }` → `commit()`. `DeleteVia` already journals
  (`basic_mutations.rs:36`).
- **CLI command:** current native-project surface is `datum-eda project
  place-board-via <root> --net <uuid> --x-nm <nm> --y-nm <nm> --drill-nm
  <nm> --diameter-nm <nm> --from-layer <layer-id> --to-layer <layer-id>`,
  `edit-board-via`, and `delete-board-via`.
- **MCP/AI tool:** canonical `datum.pcb.place_via`, `edit_via`, and
  `delete_via` are native-project scoped, require explicit `path`, and
  dispatch through the matching `datum-eda project ...board-via` commands.
- **AI query/context needed:** layer-transition need, via-rule limits
  (annular/drill), keepout/clearance context, `model_revision`.
- **Validating checks:** `run_drc` `ViaAnnularRing`, `ViaHole`,
  `ClearanceCopper`.
- **Proof slice:** datum-test — place a via on a net, annular/hole DRC
  pass; delete + undo round-trips; via count in board summary updates.
- **Explicitly not-supported-yet:** `add_via` has no `commit()` op
  (`routing_net.rs:159` native write). Blind/buried classification beyond
  the from/to layer pair is not modeled.

---

### 6. author_zone / edit_zone / delete_zone

- **Manual UI action:** explicitly choose Net, conductive layer, numeric Zone
  priority (`u32`) and Solid/Thermal connection intent with its dimensions, then
  draw and finish the polygon boundary or cancel. Show effective clearance from
  persisted rules/classes; the bounded fill uses the maximum actual persisted
  minimum across current board Nets conservatively. Clearance is derived, not
  a separate authored Zone field. Authors ONLY the boundary, NOT copper. Local
  undoable → direct commit. Thermal intent does not imply thermal-fill support;
  overlapping-zone priority composition remains unsupported by the bounded fill.
- **Operation emitted:** `AddZone` with the existing Zone boundary, Net, layer,
  priority and thermal fields, or `SetZone{ zone_id, replacement }` → `commit()`.
  `Zone.polygon` is the authored boundary; `ZoneFill` is derived and is NOT
  created here.
- **CLI command:** current native-project surface is `datum-eda project
  place-board-zone <root> --net <uuid> --vertex x,y --layer <layer-id>
  --thermal-gap-nm <nm> --thermal-spoke-width-nm <nm>` and
  `edit-board-zone <root> --zone <uuid> ...` and `delete-board-zone`.
- **MCP/AI tool:** canonical `datum.pcb.place_zone`, `edit_zone`, and
  `delete_zone` are native-project scoped, require explicit `path`, and
  dispatch through the matching `datum-eda project ...board-zone` commands.
  `fill_zones` is
  separate generated-evidence production, exposed through
  `datum.check.fill_zones`.
- **AI query/context needed:** net to pour, layer, board outline,
  keepouts, priority vs other zones, `model_revision`.
- **Validating checks:** boundary closed / simple / on-board; DRC and
  export act on FILLED copper only, never the boundary (ZoneFill
  honesty).
- **Proof slice:** datum-test — author a GND zone boundary → board shows
  a `Zone` with `ZoneFill{Unfilled}`; export emits NO copper plus a hard
  finding.
- **Explicitly not-supported-yet:** `commit()` op missing
  (`routing_net.rs:124` native write). `ZoneFill{Unfilled}` derived
  state exists through the resolver and blocks copper export, but no
  `Filled` geometry, `Stale` invalidation, or fill provenance exists yet.

---

### 7. fill_zones

- **Manual UI action:** explicit Fill All Zones / Repour (KiCad B, Altium
  Shift+B). Recomputes derived copper from boundaries. NOT an authored
  mutation — it refreshes revision-keyed derived state.
- **Operation emitted:** `SetZoneFill{ zone_id, previous_zone_fill,
  zone_fill }` through the journaled generated-evidence path. The record is
  keyed by `model_revision` and source-zone revision, writes
  `ZoneFill{ Filled|Unsupported, islands, provenance }`, and remains derived
  evidence rather than authored copper. `previous_zone_fill` is captured from
  resolver/journal-materialized evidence, not from the promoted JSON file
  alone, so undo restores stale or missing-promoted prior fill evidence
  exactly. Scope (all / zone / net) is a filter PARAMETER, not separate tools.
- **CLI command:** `datum-eda check fill-zones <p> [--zone <uuid>]
  [--net <netid>]`; compatibility `datum-eda project fill-zones` remains
  during taxonomy migration.
- **MCP/AI tool:** `fill_zones` and canonical `datum.check.fill_zones`
  — first-slice derived-state producer stubs. AI checks `ZoneFill` state
  before relying on copper.
- **AI query/context needed:** `model_revision` (to detect `Stale`), zone
  boundaries, obstacles, clearances.
- **Validating checks:** post-fill DRC on the resulting copper;
  island/thermal reporting; `Stale` flag if `model_revision` advanced
  since the last fill.
- **Proof slice:** datum-test — author a zone (`Unfilled`) → `fill-zones`
  → `ZoneFill{Filled}` with islands; move a component → `ZoneFill` marked
  `Stale` (not silently wrong); export uses only `Filled` copper.
  A successful version-2 `Filled` result may also have zero islands, as the
  PM054 reconciliation below specifies. Present Unfilled, current Filled
  (including verified empty), Stale and recorded Unsupported distinctly;
  Unsupported produces no approximate copper and preserves the authored boundary.
- **Explicitly not-supported-yet:** the real pour solver remains
  unimplemented beyond the bounded same-net and single rectangular pad/via
  cutout envelope: no general clearance subtraction, antipads, thermal spokes,
  arbitrary obstacle avoidance, general multi-island decomposition, or richer
  fill provenance. `datum-eda check fill-zones` persists `Unsupported`
  generated evidence for those cases rather than fake copper. The honesty half
  is
  implemented: authored zones derive `Unfilled`, emit hard findings, and
  are withheld from copper export.

---

### 8. author_keepout

- **Manual UI action:** draw a keepout/rule-area polygon, choose layers +
  kind (route / via / copper / component). Local undoable → direct
  commit. Edit/delete by uuid.
- **Operation emitted:** `AddKeepout{ polygon, layers[], kind }` →
  `commit()`. The `Keepout` type exists (`board_types.rs:74`). Kept
  distinct from `author_zone`: a keepout has no net and no fill state, so
  merging would corrupt the ZoneFill honesty boundary that `fill_zones`
  depends on.
- **CLI command:** current native-project surface is `datum-eda project
  place-board-keepout <root> --kind <kind> --vertex x,y --layer <layer-id>`,
  plus `edit-board-keepout` and `delete-board-keepout`.
- **MCP/AI tool:** canonical `datum.pcb.place_keepout`, `edit_keepout`,
  and `delete_keepout` are native-project scoped, require explicit `path`,
  and dispatch through the matching `datum-eda project ...board-keepout`
  commands.
- **AI query/context needed:** region to protect, affected layers, kind
  semantics, `model_revision`.
- **Validating checks:** DRC honors the keepout as an obstacle for
  matching-kind tracks/vias/copper; the route kernel treats it as a
  blockage (`route_segment_blockage.rs`).
- **Proof slice:** datum-test — place a route-keepout, draw a track
  through it → DRC/route finding; undo removes the keepout.
- **Explicitly not-supported-yet:** `commit()` op missing
  (`layout.rs:429` native write). Keepout enforcement in interactive DRC
  vs only the route kernel needs unification.

---

### 9. set_board_outline

- **Manual UI action:** define or redefine the board edge polygon
  (Edge.Cuts) with the board-wide Outline tool — no copper layer or Net
  input applies. Place vertices on the shared grid/snap in project units;
  Finish/Enter closes the last edge back to the first vertex, and
  Escape/Cancel abandons the draft, preserving the current outline. An
  invalid Finish (not closed / not simple / zero area) refuses with the
  reason and leaves the vertices editable; nothing is written for an
  invalid draft or against a changed source. A valid Finish is one
  undoable replacement with the previous outline captured for undo; no
  separate confirmation mechanism. Route and zone Fill board-edge support
  is currently rectangular-only; a nonrectangular outline is saved
  exactly as drawn and promises no new solver.
- **Operation emitted:** `SetBoardOutline{ polygon }` → `commit()`.
  Replaces the authored outline; the previous outline is captured for
  undo.
- **CLI command:** current native-project surface is `datum-eda project
  set-board-outline <root> --vertex x,y ...`.
- **MCP/AI tool:** canonical `datum.pcb.set_outline` is native-project
  scoped, requires explicit `path` plus outline vertices, and dispatches
  through `datum-eda project set-board-outline`.
- **AI query/context needed:** current outline, component extents that
  must fit, mounting/keepout context, `model_revision`.
- **Validating checks:** outline closed / simple; components/zones
  outside the outline → findings; board-edge clearance DRC.
- **Proof slice:** datum-test — read the current outline, set a larger
  rectangle, undo restores the original polygon byte-for-byte; an
  off-board component is flagged.
- **Explicitly not-supported-yet:** final landing and the normal GUI
  refresh of the implemented native outline
  preparation/registration/controls — the canonical `SetBoardOutline`
  operation, revision-guarded native builder, CLI and native GUI
  implementation exist, with bounded ordinary application proof (36
  stages, 9 captures, five engine checks) recorded under
  `dat-practical-pcb-design-3qbp`. Cutouts / multiple-hole outline
  representation is minimal.

---

### 10. edit_stackup

- **Manual UI action:** Layer Stack Manager — layer count,
  copper/dielectric thickness, material, layer names. Visible config edit
  → direct commit; impedance target metadata lives on nets, not stackup
  layers.
- **Operation emitted:** `SetStackup{ layers[] }` → `commit()`. The
  `StackupLayer` type exists
  (`command_exec_board_stackup.rs` / `stackup.rs`).
- **CLI command:** current native-project surface is `datum-eda project
  set-board-stackup <root>
  --layer <id:name:type:thickness_nm[:dielectric_constant][:loss_tangent][:copper_weight_oz][:roughness_um][:material_name]>
  ...` plus `add-default-top-stackup`. The four-field tuple remains valid and
  leaves material metadata unset.
- **MCP/AI tool:** canonical `datum.pcb.set_stackup` and
  `datum.pcb.add_default_top_stackup` are native-project scoped and dispatch
  through the matching `datum-eda project ...stackup` commands.
- **AI query/context needed:** current stackup, material metadata, layer count
  needed for routing, `model_revision`; impedance solving remains deferred.
- **Validating checks:** track/via/zone layer references resolve to
  existing stackup layers; via from/to layers valid.
- **Proof slice:** datum-test — set a 4-layer stackup, confirm via
  from/to-layer ops can target inner layers; undo restores 2-layer;
  orphan-layer references flagged.
- **Explicitly not-supported-yet:** The controlled-impedance solver is
  deferred; per-net `ImpedanceSpec` metadata is authorable separately.

---

### 11. set_design_rules / set_net_class

- **Manual UI action:** Board Setup rules editor — clearance, track
  width, via sizes, annular; assign nets to net classes. Config edit →
  direct commit; broad-scope changes may preview.
- **Operation emitted:** `SetDesignRule` / `SetNetClass` → `commit()`.
  Both already journal (`assign_package_rule.rs:194/272`).
- **CLI command:** `datum-eda project board set-design-rule ...` ;
  `set-net-class --net <uuid> --class <name> --clearance --track-width`
  (exists).
- **MCP/AI tool:** `set_net_class` (exists, dispatch.rs:243);
  `set_design_rule` (engine op + daemon dispatch exist at
  dispatch.rs:259; verify MCP catalog exposure). Native board net-class CRUD
  now also has canonical MCP coverage via `datum.pcb.place_net_class`,
  `edit_net_class`, and `delete_net_class` over the matching journaled
  `datum-eda project ...board-net-class` commands.
- **AI query/context needed:** current rules/net classes, the `RuleType`
  taxonomy (`Connectivity`, `ClearanceCopper`, `TrackWidth`, `ViaHole`,
  `ViaAnnularRing`, `SilkClearance`, `ProcessAperture`), nets needing
  constraints.
- **Validating checks:** rule changes re-trigger `run_drc`; net-class
  membership consistent with connectivity.
- **Proof slice:** datum-test — set a tighter clearance → `run_drc`
  surfaces a new `ClearanceCopper` violation (clean before); undo
  restores the rule and clears findings.
- **Explicitly not-supported-yet:** diff-pair / length-match rule classes and
  controlled-impedance solving/enforcement are not modeled yet. Per-net
  `ImpedanceSpec` target metadata is model-backed and CLI-authorable, but
  Altium-style rule-query scoping remains absent; scope is per-net / per-class
  only.

---

### 12. inspect_edit

- **Manual UI action:** select object(s) (filter by type), open the
  Inspector, edit shared properties (width, net, layer, side, value,
  reference, LOCKED) across the selection. Each commit goes through the
  typed op for that property.
  Focus-owned Route/Zone configuration uses this same Inspector. Distinguish
  authored inputs from effective clearance, available measurements and fill
  evidence; missing evidence is not a successful check. Native Rule priority
  retains its existing `u64` range, independently of Zone priority (`u32`).
- **Operation emitted:** Selection is NOT an Operation (consumer state,
  per the spine — never journaled; exposed read-only via
  DatumQueryTool `selection.describe`). Edits emit the relevant typed op:
  `SetValue` / `SetReference` (exist), `SetPadNet`, `SetComponentLocked`,
  track-width/layer edit. Multi-object edit = one `OperationBatch` (one
  undo entry). `SetComponentLocked` is FOLDED HERE as a boolean property,
  not its own tool.
- **CLI command:** `datum-eda project board inspect --root <p> --uuid <u>`
  (read); property edits use the specific verb: `set-value`,
  `set-reference`, `set-pad-net`, `set-locked`, `edit-pad`, `edit-track`.
- **MCP/AI tool:** `get_board_summary` / `get_components` (read, exist,
  fold under DatumQueryTool); `set_value` / `set_reference` (write,
  exist); `set_locked` + multi-object batch (gap). Current canonical
  native-project MCP coverage includes `datum.pcb.place_pad`, `edit_pad`,
  `delete_pad`, `set_pad_net`, and `clear_pad_net` over the matching
  journaled `datum-eda project ...board-pad...` commands.
- **AI query/context needed:** object properties at `model_revision`;
  which fields are authored vs derived (refdes display vs
  `ComponentInstance` identity).
- **Validating checks:** type-appropriate DRC after each property commit;
  reference uniqueness; net exists; the locked flag guards subsequent
  move/flip/route.
- **Proof slice:** datum-test — read footprint props, `set_value` +
  `set_reference`; toggle locked then attempt move → rejected; batch set
  net on two pads → ONE undo entry; a refdes change leaves the
  `ComponentInstance` Uuid unchanged.
- **Explicitly not-supported-yet:** no unified Inspector/selection model
  in the engine; per-property native-CLI writes (`pad.rs`,
  `component_mutations.rs` locked, `component_value/reference.rs`) bypass
  `commit()`. Multi-object batch edit not wired as a single
  `OperationBatch`. Board dimensions and board text now have canonical MCP
  coverage through `datum.pcb.place_dimension`, `edit_dimension`,
  `delete_dimension`, `place_text`, `edit_text`, and `delete_text`.

---

### 13. run_drc

- **Manual UI action:** Design > Run DRC (batch) + online DRC while
  editing. A read-only check pass → `CheckRun` / `CheckFinding`, never an
  authored mutation.
- **Operation emitted:** NONE (read/derived). Produces a revision-keyed
  `CheckRun{ model_revision, findings[] }`. This folds under DatumCheckTool
  (`datum-eda check run --domain drc`); `run_drc` survives only as a thin
  compatibility alias. Repairs are proposal-first via DatumProposalTool,
  never silent edits.
- **CLI command:** `datum-eda project board drc --root <p> [--rules
  clearance_copper,track_width,...]` (alias of `datum-eda check run --domain
  drc`).
- **MCP/AI tool:** `run_drc` / `drc` (exist, dispatch.rs:455).
- **AI query/context needed:** active `RuleType`s, `model_revision` (to
  key findings), object IDs per finding so AI targets repairs as
  proposals.
- **Validating checks:** self-validating; the 0% FP/FN gate against the
  corpus; findings carry affected object IDs + rule basis.
- **Proof slice:** datum-test — `run_drc` on the imported board, finding
  count/identity stable across runs at the same `model_revision`;
  introduce a clearance violation via move, re-run, exactly one new
  finding keyed to the moved object.
- **Explicitly not-supported-yet:** zone-copper DRC blocked on missing
  `ZoneFill` (cannot check pour copper honestly). Proposal-based
  auto-repair not wired. The DRC rule set is hard-coded in dispatch.rs:455
  instead of a `CheckProfile` parameter (a shared-surface gap).

## Minimal-Set Recommendation

Thirteen surviving tools, down from a 17-across-13 framing, by folding
`set_component_locked` into `inspect_edit` as a typed boolean property.
The set maps 1:1 onto the irreducible PCB authoring verbs:

1. `place_component`
2. `move_rotate_flip_component`
3. `align_distribute` (one mode-parameterized batch)
4. `draw_track` / `delete_track`
5. `place_via` / `delete_via`
6. `author_zone` / `delete_zone` (boundary only)
7. `fill_zones` (separate explicit derived refresh)
8. `author_keepout`
9. `set_board_outline`
10. `edit_stackup`
11. `set_design_rules` / `set_net_class`
12. `inspect_edit` (property edits incl. locked; selection read-only)
13. `run_drc` (alias of DatumCheckTool drc domain)

The single highest-leverage requirement is NOT a new tool: it is
collapsing the two write paths into ONE `commit()`/journal primitive.
Imported-board ops journal correctly, but 112 native-write call sites
across 8 CLI files write board JSON directly via `load_native_project` +
`write_canonical_json` — the private-writer migration defect the audit
forbids (audit lines 60-61, 129-132, 344-346). Retiring those writers so
each CLI verb emits a typed Operation is the load-bearing work; the tool
names mostly already exist as CLI verbs.

AI leverage concentrates in three batch/derived tools that deserve
first-class MCP exposure: `align_distribute` (one batch op, not eight),
`fill_zones` (derived, revision-keyed, scope as a filter param), and
`run_drc` (findings drive proposals). The rest are mechanical
UI-gesture-to-op mappings.

`author_zone` and `author_keepout` are deliberately kept separate (not
merged) because a keepout has no net and no fill state, so merging would
corrupt the ZoneFill honesty boundary that `fill_zones` depends on.

## Omitted / Redundant Tools

A redundant tool is a defect. The following were considered and cut, each
justified against real-world practice.

- **`set_component_locked` (standalone tool)** — FOLDED INTO
  `inspect_edit`. Locked is a boolean property of `PlacedPackage`
  (`board_types.rs:18`), identical in kind to value/reference. Altium and
  KiCad both set lock via the inspector/properties checkbox, never a
  dedicated verb. The typed op `SetComponentLocked` still exists as the
  mechanism; it just is not its own tool. A tool per editable boolean is
  catalog bloat.

- **`align-left` / `align-right` / `align-top` / `align-bottom` /
  `distribute-h` / `distribute-v` (6 separate tools)** — one
  `align_distribute(mode=...)` op emitting one `OperationBatch`. Altium
  ships toolbar buttons but they are one operation with a mode parameter;
  six tools would be six ways to spell one batch op.

- **Separate `add-track-segment` / `add-track-arc` / `add-track-chain`**
  — one `draw_track` op taking a `points[]` polyline with an optional
  per-segment arc flag. KiCad/Altium model arcs as a track attribute, not
  a distinct primitive.

- **`repour-selected` / `repour-all` / `repour-net` (3 tools)** — one
  `fill_zones` with optional `--zone`/`--net` filter. Fill is
  derived-state regeneration keyed by `model_revision`; scope is a
  parameter, not a distinct tool.

- **`set-track-width` / `set-track-net` / `set-track-layer` /
  `set-via-size` as standalone top-level tools** — property edits
  surfaced through `inspect_edit`, reducing to typed property ops
  (`edit-track`, `edit-pad`, `set-pad-net`). The Inspector is the
  surface, the typed op is the mechanism; one tool per editable field is
  bloat.

- **standalone `select` / `deselect` / `selection-filter`** — per the
  spine, selection is consumer-side interactive state, never an Operation
  and never journaled. Exposed only via DatumQueryTool
  `selection.describe`, never as a mutation tool.

- **dedicated PCB-domain undo / redo tools** — undo/redo are global
  journal-cursor operations (engine `undo()`/`redo()` already exist,
  unexposed in CLI). They belong to DatumJournalTool, surfaced once
  project-wide, not per domain.

- **`route-differential-pair` interactive authoring tool** — for the
  first slice, diff-pair is a net-class attribute plus the existing
  route-proposal kernel, not a distinct hand-route tool. Flagged
  not-yet-supported rather than given a premature dedicated tool.

- **generic `place_graphic_primitive` for all board graphics** — cut from
  this slice. Board text is covered directly by canonical
  `datum.pcb.place_text`, `edit_text`, and `delete_text` aliases over the
  journaled `datum-eda project ...board-text` commands. A future generic
  graphic-primitive model may fold text, drawing, and documentation graphics
  into a richer shared surface.

## Shared Surface

This contract does not restate the seven shared operations. It references
them from `docs/contracts/AI_CLI_MCP_TOOL_SURFACE.md` by name:

- **DatumToolSession + DatumContextEnvelope** — every PCB tool invocation
  opens a project-scoped capability envelope carrying `session_id`,
  `actor_type`, `project_id`/`project_root`, `model_revision` read at
  creation, capabilities, and provenance seed. No PCB tool mints its own
  session. A tool refreshes context before propose/apply if its envelope
  `model_revision` is stale.
- **DatumQueryTool** — all PCB reads (`get_board_summary`,
  `get_components`, `get_unrouted`, `get_net_info`, `get_design_rules`,
  `selection.describe`) fold under `datum-eda query pcb.*` as a family
  parameter, not new tools. Cross-domain joins key on `ComponentInstance`,
  never refdes.
- **DatumCheckTool** — `run_drc` folds under `datum-eda check run --domain
  drc`; the DRC rule set becomes a `CheckProfile` parameter.
  `CheckFinding`s are revision/fingerprint-keyed, with explanation and
  `suggested_next_action` as fields.
- **DatumProposalTool** — high-risk/cross-domain/batch/destructive/
  AI-originated PCB mutations (board-bound deletes, bulk operations,
  AI-originated authoring) flow through one proposal lifecycle. Repair
  generators reuse the typed ops above, they are not new mutation
  primitives.
- **DatumCommitTool** — THE only mutation gateway. Every typed
  `OperationBatch` above flows through the single `commit()`. Any
  per-domain board save/write is a FORBIDDEN private path (the 112
  native-write sites are the migration defect to retire). Object removal
  reduces to the shared `DeleteObjects{ids:[ObjectId]}` op (object type
  recoverable from the id); the `delete_track`/`delete_via`/`delete_zone`/
  `delete-keepout` verbs paired with their authoring tools above are the
  existing engine-named ops and the UI gesture spellings of that one
  shared delete — not a PCB-private delete contract. Board-bound / bulk
  deletes escalate to a Proposal.
- **DatumArtifactTool** — manufacturing projection/export is owned there
  (Gerber/drill/BOM/PnP), never by a PCB authoring tool. ZoneFill honesty
  is enforced at the projection boundary: only `ZoneFill{Filled}`
  contributes copper.
- **DatumJournalTool** — global `datum-eda journal list|show|undo|redo`. PCB
  ships no per-domain undo/redo; removal is undo of the originating
  transaction.

## Proof Slice & Fixture

**Fixture:** the datum-test KiCad project at
`/home/bfadmin/Documents/kicad_projects/Datum-eda/datum-test/datum-test.kicad_pcb`
(43 footprints, largely unrouted — ideal for place/move/flip/route/via/
zone authoring and unrouted-count regression). This is the canonical M7
regression fixture per user memory.

- Use it **imported** (Import Map `import_key` identity) for
  move/rotate/flip/delete/route/DRC proof slices, and as the seed board
  for authoring tracks/vias/zones/keepouts.
- For greenfield authoring ops needing a native (non-imported) project,
  **request a small native board project from the owner** rather than
  fabricating one, per the no-synthetic-fixture rule.

**Current proof slices:** native board authoring now routes through the engine
native-write facade and journaled substrate; the Tier D matrix gate
(`scripts/check_pcb_layout_tool_matrix.py`) locks the 13 logical PCB buckets
against the concrete public registry. `datum.pcb.align_components` is the
single mode-parameterized align/distribute surface: the engine computes a batch
of `SetBoardPackagePosition` operations, skips locked components with explicit
report fields, and commits one journal transaction/undo step. Native
`fill_zones` remains a generated-evidence producer under `datum.check`, not a
PCB source mutation.

## Not-Yet-Supported

- The `ZoneFill` subsystem is partially implemented. Resolver-derived
  `Unfilled` state, zone-fill query/check findings, and copper-export
  gating exist; `fill_zones` now persists `Filled` islands for closed,
  no-thermal zones whose intersecting board pads/tracks/vias are same-net,
  plus rectangular foreign pad/via/orthogonal-track cutouts with positive
  netclass clearance when the inflated obstacles are strictly contained and
  non-overlapping, while non-orthogonal different-net tracks,
  overlapping/touching obstacles, unresolved component pads, keepouts,
  thermals, and general
  clearance-subtraction cases produce
  `Unsupported` evidence. Resolver validation rejects invalid generated
  evidence before it can render:
  `Filled` islands must be closed, non-degenerate, and non-self-intersecting,
  while `Unfilled`/`Unsupported` evidence must not carry islands. The
  remaining large gap is the real pour solver/projection side: clearance
  subtraction, antipads, thermal spokes, obstacle avoidance, multi-island
  decomposition, and richer fill provenance. `fill_zones` persistence is
  classified as generated evidence and routes through journaled `SetZoneFill`
  operations rather than CLI-local raw JSON writes; `SetZoneFill` and
  `DeleteZoneFill` payloads are validated against their operation ids before
  model application and shard staging.
- Component lifecycle/property/transform operations now have native-project
  MCP coverage via `datum.pcb.place_component`, `move_component`,
  `rotate_component`, `flip_component`, `delete_component`,
  `set_component_reference`, `set_component_value`, `set_component_part`,
  `set_component_package`, `lock_component`, and `unlock_component` over
  journaled native project CLI paths. The flat legacy session tools remain
  compatibility surfaces. Richer GUI flip UX and broader geometry families
  remain pending.
- Align/distribute now exists as one mode-parameterized direct-commit tool:
  `datum.pcb.align_components` / `datum-eda project align-board-components`.
  It emits a single guarded `OperationBatch` containing the required
  `SetBoardPackagePosition` operations; per-mode align tools remain forbidden.
- Track/via/zone authoring now has native-project MCP coverage via
  `datum.pcb.draw_track`, `edit_track`, `delete_track`, `place_via`,
  `edit_via`, `delete_via`, `place_zone`, and `delete_zone` over journaled
  native project CLI paths. Full generic `commit()` op vocabulary coverage,
  richer route interaction, and GUI-native editing remain pending.
- Pad and net-class authoring now has native-project MCP coverage via
  `datum.pcb.place_pad`, `edit_pad`, `delete_pad`, `set_pad_net`,
  `clear_pad_net`, `place_net`, `edit_net`, `delete_net`,
  `place_net_class`, `edit_net_class`, and `delete_net_class` over
  journaled native project CLI paths.
- Board setup now has native-project MCP coverage via
  `datum.pcb.set_board_name`, `set_outline`, `set_stackup`, and
  `add_default_top_stackup` over journaled native project CLI paths.
- Keepout authoring now has native-project MCP coverage via
  `datum.pcb.place_keepout`, `edit_keepout`, and `delete_keepout` over
  journaled native project CLI paths.
- Dimensions and board text now have native-project MCP coverage via
  `datum.pcb.place_dimension`, `edit_dimension`, `delete_dimension`,
  `place_text`, `edit_text`, and `delete_text` over journaled native project
  CLI paths.
- Diff-pair and length-matched routing are deferred (net-class attribute
  + kernel), not given dedicated authoring tools.
- Altium-style rule-query scoping is absent; scope is per-net/per-class
  only.
- CLI undo/redo is unexposed (`main_project.rs`); engine `undo()`/`redo()`
  exist and are daemon-bridged.
- Push-and-shove and interactive-width-from-rules are out of scope (the
  route-proposal kernel covers automated routing).
- Blind/buried via classification beyond from/to layer pair, board
  cutouts/multi-hole outlines, and the controlled-impedance solver are
  deferred (Standards Audit stub only).
- Generic board-graphic unification is deferred into a future
  `place-graphic-primitive` op; dimension and board-text authoring have
  dedicated canonical MCP coverage in this slice.

## Open Owner Questions

1. Native board authoring (track/via/zone/keepout/outline/stackup/pad/
   component-layer/value/reference/locked/text/dimension) writes board
   JSON directly across 112 call sites in 8 CLI files, bypassing
   `commit()`/journal. Confirm retiring these private writers into typed
   Engine operations is the FIRST PCB-domain implementation slice,
   blocking everything downstream.
2. `fill_zones` currently ships as a minimal generated
   projection/provenance stub that records `Unsupported`. Decide when the
   real copper-fill solver enters scope.
3. Component flip/change-side: the first `SetComponentSide` substrate slice
   now journals side changes and mirrors owned pad geometry. The user-facing
   native CLI spelling is `flip-board-component`, with
   `set-board-component-layer` retained as compatibility. Canonical MCP
   aliases now exist for native-project move, rotate, and flip with explicit
   project path/component/transform arguments. Richer GUI behavior and
   multi-select batching remain open.
4. Confirm `align_distribute` is ONE mode-parameterized batch op
   (recommended) rather than discrete align tools, and confirm
   direct-commit (visible/undoable) over proposal-first for bulk geometry
   moves.
5. Confirm `set_component_locked` should be a property edit under
   `inspect_edit` (recommended) rather than a standalone tool.
6. Should interactive freehand track drawing be in the first slice at
   all, or should hand-routing defer to the route-proposal kernel while
   only `delete_track` + apply-proposal are exposed early?
7. Confirm diff-pair and length-matched routing are deferred (net-class
   attribute + kernel) and not given dedicated authoring tools in the
   first matrix.
8. Confirm CLI undo/redo should be a global project-level command (under
   DatumJournalTool), not per-PCB-domain.
9. Board-text and dimension authoring exist as native-write CLI verbs but
   are omitted from the surviving matrix as low-leverage graphic
   primitives slated to fold into a future place-graphic op. Confirm this
   deferral, or are silkscreen text/dimensions required in the first
   authoring slice?
10. Altium-style rule-query scoping vs current per-net/per-class only — is
    scoped-rule expressiveness in scope for the first rules slice or
    deferred?

## PM053 C01–C03 owning reconciliation — 2026-10-01

[PM053](../decisions/PRODUCT_MECHANICS_053_ELECTRICAL_IDENTITY_AUTHORITY.md) ratifies stable NetId final-state atomic nomination/fallback,
explicit logical-to-board identity relationships (pending/mismatch are lawful
incomplete states), and semantic Bus declarations with occurrence-qualified
bindings. These clauses control conflicting earlier summaries in this document:
read/cache/reopen never allocate identity; display rename preserves identity,
while a label edit changing electrical groups follows recorded transitions.
Bus drawing split/member reorder does not split its declaration; semantic split/
merge explicitly records survivor and complete redistribution. A declaration
can resolve with zero drawings. Full interface equality differs from related
subset/remapping; names/member equality never establishes Bus identity and Bus
has no board projection. Occurrence identity is source plus stable instance path.
Malformed references refuse atomically; pending/mismatch must never be published
as complete cross-domain Net selection. Authored identity/binding source is
distinct from recomputable graph/projection geometry. Canonical writes and replay
retain all recorded identities. No C04–C07, M1 numerical policy, geometry/CAM
support, selection mutation or native acceptance is ratified by this amendment.


## PM054 C04–C06 owning reconciliation

The owner-ratified [PM054](../decisions/PRODUCT_MECHANICS_054_NOMINAL_COPPER_DERIVED_AUTHORITY.md)
controls conflicting earlier contact/Run, Zone qualification and Track summaries
in this document. A Run is complete within its origin's resolved Net assignment
on actual conductive layers/current geometry; foreign-Net contacts remain separate
fault evidence. Unknown assignment or required geometry is typed unavailable.

One authored Zone identity has an engine-owned revision/basis-bound component
qualifier. Acquisition uses occupied copper and refuses ambiguous nonpoint origin.
Exact unchanged-region equivalence or validated generator/transaction lineage
can prove a unique successor; overlap/proximity/source survival alone cannot.
Split or verified deletion clears; current Unknown requests reacquisition; missing,
stale or unsupported basis suspends rather than proves deletion. Current solved
empty fill clears. Undo does not resurrect dissolved selection. Object projection
remains one authored Zone; Run projects only its acquired connected copper.

Generated ZoneFill version 2 permits successful Filled with zero islands, retaining
nonempty provenance and exact model/source-zone basis. Version 1 nonempty Filled
retains meaning; omitted version is legacy 1; old Unsupported is never empty.
New producers write version 2, and incompatible readers refuse explicitly.

Track may store an optional integer-nm on-arc midpoint; absence preserves straight
source. Distinct noncollinear start/mid/end define the directed locus, including
major sweeps, with existing UUID/Net/layer/width. Canonical writes, inverse, undo/
replay/reopen preserve these anchors. Nominal copper uses width/2 including half-
nm radii, certified pair predicates and checked arithmetic; rendering/chords/
rounded graphic angles cannot establish geometry or membership. Invalid source
refuses atomically; unsupported consumers disclose source-bound capability.

E2–E4 nominal execution and focused independent review are owner-authorized.
C07/M1 manufacturing policy and mandatory rational-center CAM/T04 remain deferred
and unpassed. This amendment supplies no approximation allowance, general CAM
claim, full foundation/S5A acceptance or selection-triggered design mutation.
