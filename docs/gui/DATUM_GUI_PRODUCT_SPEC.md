# Datum GUI Product Specification

> **Status**: Governed active planning spec.
> **Authority**: Realization of
> `docs/decisions/PRODUCT_MECHANICS_019_GUI_PRODUCT_MODEL.md`.
> **Depends on**:
> decisions 001, 002, 004, 005, 006, 007, 014, 015, and 016, plus
> `docs/contracts/UI_LAYOUT_SYSTEM_CONTRACT.md`.
> **Scope**: Human-driven Datum desktop GUI product model and recovery plan.

## Purpose

Define the GUI Datum must become before more GUI implementation expands. This
spec replaces ad hoc M7 review-shell momentum with one product model that can be
implemented, tested, and reviewed by the human operator.

This document is intentionally one spec. It does not create separate schematic,
PCB, library, terminal, or manufacturing GUI specs. Narrower contracts can be
created later only when this product model is accepted and a bounded
implementation slice needs one.

## Product Standard

Datum's GUI is complete only when a human can operate the core EDA workflow from
the application itself:

- open or create a project;
- inspect project/library/schematic/PCB/manufacturing state;
- load/import/export through visible application commands;
- select objects and inspect properties;
- invoke tools from menus, toolbar/tool palettes, shortcuts, and command
  palette;
- commit direct manual edits through the engine operation/journal path;
- run checks and inspect findings;
- view manufacturing outputs and validation;
- use a real terminal for shell workflows without the terminal substituting for
  the GUI editor.

Backend capability is not product completion unless the GUI exposes it in a
human-operable way or the spec explicitly marks it as headless-only.

## Reference Inputs

Internal research inputs to mine before any external re-research:

- `docs/ALTIUM_LESSONS.md`
- `docs/HORIZON_ANALYSIS.md`
- `docs/EAGLE_BLUEPRINT.md`
- `docs/POOL_ARCHITECTURE.md`
- `docs/gui/REFERENCE_STUDY.md`
- `docs/gui/FOUNDATION.md`
- `docs/gui/WORKSPACE_MODEL.md`
- `docs/gui/INTERACTION_MODEL.md`
- `docs/gui/VISUAL_LANGUAGE.md`
- `docs/gui/TECHNICAL_PRINCIPLES.md`
- `docs/gui/M7_BOARD_REVIEW_FIDELITY_GAP.md`
- `docs/gui/M7_IMPORTED_BOARD_FIDELITY_PLAN.md` as historical fidelity
  analysis only, not active roadmap authority.
- `docs/gui/DATUM_GUI_VISUAL_REGRESSION_HARNESS.md` and the M7 render/text
  technical notes as subordinate renderer references only, not product-shell or
  roadmap authority.

External reference review should be used to verify current professional UX
expectations, not to restart research from zero.

## Schematic and Library Surface Specification Successor

The `GUI-SURFACE-SPECS` Frontier item turns the product model into buildable
schematic-editor and library-browser surface contracts. It is planning work
only: it does not authorize implementation, dependencies, or a GUI mutation
path.

<!-- REQ:GUI-SURFACE-SPECS:SURFACE-S01 -->
SURFACE-S01 inventories current schematic and library requirements, prototypes,
research, code seams, object authority, and unresolved product questions before
either surface contract is refined.

<!-- REQ:GUI-SURFACE-SPECS:SURFACE-S02 -->
SURFACE-S02 produces a buildable schematic-editor visual and interaction
contract, including document/hierarchy behavior, viewport tooling inheritance,
read-only versus authoring boundaries, accessibility, and honest conformance
dispositions.

<!-- REQ:GUI-SURFACE-SPECS:SURFACE-S03 -->
SURFACE-S03 produces a buildable library-browser and library-object surface
contract across symbols, units, parts, packages, footprints, padstacks,
pin-pad maps, models, metadata, and validation, with honest conformance
dispositions.

<!-- REQ:GUI-SURFACE-SPECS:SURFACE-S04 -->
SURFACE-S04 reconciles the two surface contracts with the shared shell,
selection/inspection tooling, manual-first workflow, engine authority, visual
prototype inventory, specification governance, and roadmap dependencies.

<!-- REQ:GUI-SURFACE-SPECS:SURFACE-S05 -->
<!-- OWNER:GUI-SURFACE-SPECS:SURFACE-S05:SURFACE-S05 -->
SURFACE-S05 records the owner's visual and product disposition, resolves or
explicitly defers every remaining owner question, and selects a bounded
implementation successor without granting execution authority implicitly. PM062
records the delegated S05 disposition and separate finite library GUI grant;
its receipt preserves HUMAN, runtime and source/standards qualification boundaries.

## Shell Contract

The recovered GUI shell must include:

- top application menu;
- primary toolbar or tool strip;
- document tabs or document switcher;
- central editor viewport area;
- project/navigation browser;
- inspector/properties panel;
- layers/appearance/filter panel;
- checks/issues panel;
- manufacturing/output panel;
- bottom or side terminal area with real PTY sessions;
- Application Status Bar candidate (retention and contents deferred under
  `DATUM_APPLICATION_STATUS_BAR_GUIDANCE.md`); selection, coordinates, and active
  tool MUST remain legible near their engaged pane regardless, while model/check/
  background state needs a durable global route whether or not the strip remains.

Minimum top menu:

- File: New Project, Open Project, Import, Save, Save As, Export, Close.
- Edit: Undo, Redo, Cut, Copy, Paste, Delete; Preferences submenu with Global
  Preferences and Project Preferences. Project Preferences is disabled when no
  Project is open.
- View: Fit, Zoom, Pan, Layer Visibility, Panels, Reset Workspace.
- Place: symbol/component/text/label/wire/track/via where enabled by the active
  editor.
- Route/PCB Tools: track, via, zone, move, align/distribute, measure.
- Project: validate, resolve/debug. Settings use the Edit > Preferences family;
  they never appear in the Project Navigator.
- Checks: run ERC/DRC/check profiles, findings, waivers/deviations.
- Manufacturing: output jobs, artifacts, generate, validate, compare, export.
- Window: documents, terminal sessions, workspace layout.
- Help: about, diagnostics, command reference.

Menu commands may be disabled before their editor exists, but their placement
defines the product information architecture. Each menu command's real backing
mechanism (verb id / native-write builder / CLI), its live/blocked/not-built
status, and the write-path plumbing it depends on are catalogued in
`docs/gui/DATUM_GUI_MENU_BINDINGS.md`.

## Document Model

The GUI hosts documents and views.

Document types:

- Project overview.
- Library browser.
- Library object editor/preview.
- Schematic Design.
- PCB board.
- Rules/check report.
- Manufacturing outputs/artifacts.
- Terminal session.

Views are presentations of documents, not separate state authorities.

Examples:

- A PCB board document may have layout, layer-focused, review, and future 3D
  views.
- A schematic document may have source-definition and hierarchy/occurrence views.
- A library part may show symbol, package, footprint, padstack, pin-pad map,
  metadata, and validation panes.

The application must always make the active project, active document, active
view, selection, active tool, and dirty/check status legible.

## Editor Authority

GUI editors must commit through the canonical engine mutation model.

Direct manual GUI edits are allowed only when they are:

- local and visible;
- directly caused by a human gesture or property edit;
- validated by engine write builders;
- represented as typed operations;
- journaled as one undoable transaction;
- refreshed through resolver state after commit.

GUI edits must become proposals when they are:

- AI/tool generated;
- destructive or broad batch changes;
- cross-domain ECOs;
- standards deviations or check repairs;
- import repair/migration edits;
- hidden changes not fully visible at the point of action.

Forbidden:

- GUI tools that mutate by writing source shards directly.
- GUI tools whose primary implementation is "type this CLI command into the
  terminal."
- GUI-only undo stacks for project state.
- terminal or agent paths with private mutation authority.

## Terminal Model

The terminal is a real PTY-backed shell session surface.

Required behavior:

- launch the user's shell in project root;
- support multiple terminal tabs/sessions;
- pass keyboard input to the PTY when focused;
- support copy/paste, resize, scrollback, lifecycle status, restart/close;
- inject Datum context through environment variables and context files;
- allow users to run CLI tools, scripts, git, and terminal agents normally.

The terminal is not:

- a command echo log;
- an activity log dressed as a terminal;
- the internal implementation of GUI editor actions;
- a separate design authority.

Activity summaries and provenance logs may exist, but they should be labeled as
logs/status, not confused with shell input/output.

## Agent Model

Agents are terminal-launched by default. The GUI may offer a terminal launcher
for installed agents, but no separate AGENTS dock is part of the product model.

Allowed first-slice behavior:

- a menu/toolbar command that opens a new terminal session prefilled or ready to
  run a configured agent command;
- context files/env vars for agents;
- agent output visible in the terminal.

Not allowed without a future decision:

- separate assistant/editor surface with its own state;
- assistant mutation controls that bypass proposal/operation review;
- an AGENTS pane that looks like a first-class editor lane.

## Board Rendering Fidelity

Board rendering is the first GUI recovery acceptance gate.

The GUI must render the `datum-test` board fixture with recognizable EDA object
classes:

- board outline and substrate/field;
- footprints/packages as grouped physical objects;
- pads with shape, size, layer, drill/plating where supported;
- tracks as copper, not generic linework;
- vias as vias, not generic dots;
- zones/pours with distinct filled/unfilled/stale states;
- silkscreen and reference/value text where supported;
- layer identity and visibility;
- selection/highlight/dim states;
- unrouted/ratsnest state distinct from copper;
- proposal/diagnostic overlays distinct from authored geometry.

Acceptance requires a human-reviewed `datum-test` visual fixture and
screenshot-golden regression. A textual unit test cannot prove board
readability.

Unsupported or lossy geometry must be surfaced explicitly as unsupported,
degraded, or hidden, not silently rendered as wrong board meaning.

## Library GUI Target

The GUI must expose native governed library data before complete native
schematic/PCB authoring can be product-real.

Target surfaces:

- library browser by pool and object kind;
- symbol preview and pin/unit inspection;
- package/footprint preview;
- padstack preview;
- part metadata and lifecycle;
- pin-pad map inspection;
- binding status and validation findings;
- provenance/standards basis where present.

First implementation can be read/preview-focused, but it must not require users
to know object UUIDs or CLI incantations for basic library inspection.

### Library Surface Contract — SURFACE-S03

This candidate refines the existing library target across all eight implemented
Pool kinds: Unit, Symbol, Entity, Part, Package, Footprint, Padstack and PinPadMap.
Models, metadata, provenance, basis and findings are linked detail surfaces;
this contract introduces no ninth Pool kind. PM062 ratifies the reviewed target
presentation after S04/combined review and delegated S05 disposition. The full reading
and exact reuse boundaries are recorded in
`docs/reviews/workflow-delivery-rollout/library-surface-route-preflight.json`.
No library source, shipped seed, importer or runtime successor is approved here.

**Browser and composition.** The library projection uses the existing single
window, document/view pane tree, focus-owned Inspector and shared viewport tools.
Its candidate composition is pool/kind navigation, named search results, selected
object detail and configured graphic preview. Search targets available names,
manufacturer/MPN, tags and parametric fields. Typed relationship navigation opens
the referenced object with its pool/revision context; matching names are not
binding evidence. Basic inspection is possible by mouse and keyboard without
UUID or terminal knowledge. Loading, empty pool, no match, missing reference,
ambiguity, stale data and read-only states have distinct observable explanations.
PM062 requires visible source/target and separate ambiguous candidates. Broader
ranking, precedence, shadowing and writable-pool policies remain deferred.

Library source files remain authored model partitions. Any search database or
index is a derived lookup aid and must not become a second writer or relationship
authority. A missing/stale index is a disclosed query condition, not evidence
that source objects disappeared. File suffixes and migration remain the separate
pending native-file catalog. The browser consumes resolved typed objects and
ownership context; this draft does not authorize guessing type from a filename,
changing storage layouts or adopting a misplaced file.

**Per-kind inspection and editing target.** Each row requires both a useful
detail view and a manual create/edit surface configured over shared tools and
native authoring. Backend availability below is a reusable seam, not GUI delivery.
Unavailable fields are shown honestly; absent metadata is never fabricated.

| Kind | Detail / manual authoring content | Current reusable seam and remaining delivery |
|---|---|---|
| Unit | Logical pin identity, name, electrical direction, alternate names and swap groups | Creation GUI supports named logical pins and electrical types, with a pin table and change review; saved-Unit editing, alternate names and swap-group controls remain pending |
| Symbol | Unit link, native graphics, pin anchors/stubs, fields, prefix, style assertions and basis | Creation GUI supports a named Unit link, one explicit rectangular body, named pin anchors and declared geometry preview; named schematic placement is available, while saved-Symbol editing and the complete graphics editor remain pending |
| Entity | Named gates, their Unit/Symbol links, prefix and multiplicity | Schema, gate authoring and reference diagnostics exist; complete multi-gate GUI pending |
| Part | Manufacturer/orderable identity, lifecycle, parametrics, datasheet/qualification metadata, Entity and physical/map/model options | Native metadata/binding builders exist; complete orderable-part browser/editor pending |
| Package | Physical body and terminals, family/code, dimensions/tolerances, height, mounting and model references | Creation GUI supports existing metadata, optional nominal dimensions/heights and terminal identity/name/role with envelope preview; saved-Package editing, tolerances, terminal positions and models remain pending |
| Footprint | Package link, positioned pads and Padstack links, origin, courtyard, silk/fab/assembly/mechanical and process geometry | Typed pad/courtyard/basic silk authoring and bounded chip/SOIC slices exist; complete editor and process consumption pending |
| Padstack | Copper by layer, drill/plating/span, annular/thermal/anti-pad and separate mask/paste policy | Native apertures include Circle/Rect and bounded RoundRect data with explicit corner ratio; the local acquisition workflow below has bounded ordinary App proof, while broader geometry and systematic consumption remain targets |
| PinPadMap | Physical pad to gate-qualified logical pin, referenced Part/Footprint and relevant Unit/Entity/Symbol/Package context | Typed gate-aware map authoring/diagnostics exist; complete map-table GUI and placed-update flow pending |

Package body/terminals and Footprint lands remain separate objects. Logical Unit
pins, graphic Symbol anchors, Entity gates and orderable Part identity must not
be flattened into one anonymous symbol record. The canonical map is
`pad -> {gate, pin}`; a name-matching suggestion is not an accepted relationship.
Usable explicit Footprint/PinPadMap authority is not overwritten by legacy
`Package.pads` or `Part.pad_map`; compatibility use remains visible at its actual
scope. The GUI must disclose unsupported/degraded representation instead of
silently converting a shape or replacing inherited process policy with zero.

**Relationships and revisions.** Detail shows declared references and resolved
targets separately, including source pool and stable identity/revision where
available. Names and MPNs are searchable labels. Dependency/where-used inspection
uses shared queries; incomplete or unavailable results cannot imply no users are
affected. Placed binding inspection shows ComponentInstance, binding roles,
pinned revisions and available overrides/provenance. A Symbol `bound_with_part`
status does not establish the complete Part–Package–Footprint–Padstack–PinPadMap
graph or production qualification.

An update candidate shows retained old/new library graphs, semantic pin/map and
geometry/process changes, complete affected occurrences and applicable check
results. Missing historical data, an unresolved revision or incomplete impact
query is explicit; latest data cannot stand in for the old graph. Opening a view
never rebinds. Decline leaves source/bindings unchanged; accepted propagation
uses the existing proposal/commit/journal path and refreshes all projections.
General retained-graph update and the ordinary affected-placement GUI remain
pending. Current frozen physical-pad history supports a narrower case and does
not establish this complete workflow.

**Source, basis, process and approval.** Detail distinguishes original source
and import trace, actual conversion support/loss, native reference validity,
standards basis/version/source/applicability, revision-qualified findings and
deviations, available review/approval, Part lifecycle and production qualification.
Approval metadata is not uniform across current kinds; absence is unavailable,
not Approved. Lifecycle is not approval. Command readiness, a successful parse,
an intact reference graph and numerical conversion fidelity are different facts
from manufacturer accuracy or standards/production qualification.

The owner's stated references are ANSI Y32.2-1975 (reaffirmed 1989), IPC-7351B
and ISO 10303-21. Display a record's actual declared basis and supported coverage;
these references do not certify content, silently restyle a symbol, establish
all generator families or select new standards rules. Copper, mask and paste
are separately inspectable by pad/layer, with their actual geometry, policy and
derivation basis. Inherit, zero offset or similarity to neighboring pads does
not establish correctness or a universal expansion/reduction repair. Unknown
and import-preserved facts remain explicit. Synthetic behavior fixtures are not
an approved seed or proof of provider conversion fidelity. Source access/rights
and approved seed acquisition remain separate recorded work.

**Models.** A Models detail lists available target, role, format/dialect, hash,
source/content reference, transform and review state. Missing content, unavailable
metadata and unsupported validation/execution are distinct. Attachment inspection
does not execute a simulator or decrypt encrypted vendor content. Part behavioural
attachment slices and path-only Package 3D references do not establish complete
governed attachment behavior across every library target. Original model bytes
and content provenance remain distinct from the native library object identity.
Manual Models controls target attach, detach and attachment-metadata editing
through the same library authoring/proposal path. They expose target, role,
format, actual content/hash and applicable transform before committing. Missing
content, invalid target/format/hash or unavailable support gives an actual
refusal; it never creates a successful attachment indication. These complete
GUI controls and their canonical history/Save/reopen proof remain pending.

**Authoring, readiness and checks.** Per-kind forms and graphical editors use
existing `library.author` semantics and engine native builders, typed
OperationBatch, commit/journal and resolver refresh. Clone creates a new identity;
rename is not identity replacement. Preview/cancel causes no authored delta.
Canonical history and project Save/reopen apply. Automated, placed-impact,
standards-repair and library-update actions retain their existing proposal
boundaries; the GUI gains no private shard writer. Approval remains a separate
guarded status action with recorded actor. Approved requires explicit human
acceptance under the existing state-transition/deviation rules; AI auto-approval
is prohibited for all library content. The status surface targets review/approval,
lifecycle and unknown-basis marking without inventing uniform current fields or
a default placement policy. Controls without an actual backed command remain
visibly unavailable.

Validation targets schema/reference/identity, pin/gate/map membership, geometry
and process basis, model integrity and placed impact. Current path/UUID/shape
checks plus CLI and graph diagnostics are not one complete final-graph validation
contract. Findings identify the target, revision and applicable basis. Not run,
unavailable and stale are different from clean. A pending commit awaits the
engine result; stale revision, unknown writer/target or unresolved dependency
explains its actual refusal without partial source/journal writes. Unsupported
generation families remain unavailable. Parametric/DXF research proposals and
estimated numbers do not become adopted schemas, profiles or capabilities.

For supported native footprint synthesis, the manual surface exposes the actual
package family, source dimensions/tolerances, selected density, declared basis/
version and process assumptions, then a reviewable generated geometry/validation
result through the existing proposal boundary. This does not select a default
basis or next family, adopt ParametricPackage/DXF mechanisms or claim complete
family coverage. Inputs and basis remain available with the generated candidate.

**Accessibility and visual frames.** All consequential controls have names,
keyboard paths and visible focus. Map/relationship correspondence and status use
text/icons as well as color. Shared scaling, contrast, selection, focused-pane
Inspector, reduced motion and Console rules apply in normal, narrow, tiled,
Zoom and Stage views, with the terminal available as its own surface.

Claude's required candidate frames are browser loading/empty/no-match/search;
each of eight selected-kind detail/editor views; multi-gate Part/map navigation;
Package/Footprint/Padstack copper-mask-paste-drill inspection; models and missing
metadata; provenance/basis/review states where represented; current/stale/
unavailable findings; create/edit/clone preview/cancel/refusal; and placed-update
old/new/impact/decline/accept plus missing-history states. Existing shell studies
contain limited library examples, not this complete visual contract. Protected
HTML remains unchanged; actual candidate frames and owner HUMAN disposition
remain pending through the owning visual lane.

**Ordinary workflow and proof disposition.** The PM062 delivery at `61b5b409` has
actual ordinary App proof and distinct reviews for named eight-kind browsing,
typed relationships and bounded Footprint/Padstack authoring, preview/cancel,
canonical history, Save/reopen and normal/narrow controls. Bounded source-pinned development availability is recorded in
`docs/reviews/workflow-delivery-rollout/library-gui-authoring-delivery.json`;
full eight-kind authoring and the broader workflows below remain
targets. Reuse existing native/CLI and narrow-picker evidence only at its exact
scope. Each delivery must identify its actual machine check,
integration workflow and visual/accessibility receipt; no prose row is a PASS.

The local footprint increment `dat-kicad-footprint-library-k0i9` configures the
existing Library acquisition and per-kind forms for installed KiCad footprint
sources and bounded rounded-pad data. The implementation keeps source preview
separate from Project definitions; only an explicit successful acquisition of a
unique refreshed target selects its Footprint (or Symbol for symbol acquisition)
and clears stale filtering. Unrelated/refused refreshes preserve prior context.
Copper and supported outlines are previewed with text/3D/process limitations
disclosed, not replaced by approval or manufacturing claims. This is bounded
development availability: independently accepted ordinary App proof (`run04`,
frozen M candidate) covers installed R0603 search/rounded preview/cancel, explicit
acquisition and typed target selection, Undo/Redo, Save and cold reopen with
unchanged canonical geometry/provenance. It is not HUMAN or full visual/assistive
qualification.
It supplies no bundled library, complete Part/PCB-transfer qualification or
positive rounded CAM claim, and changes no existing control/visual mechanism.

The creation-only Package increment also has ordinary App proof for an initially
empty native Project, canonical create/Undo/Redo/Save/reopen, named selection by
a new Footprint, malformed-input refusal and normal/narrow keyboard controls.
`docs/reviews/workflow-delivery-rollout/package-gui-creation.json` records the
source pins, distinct review and remaining qualification. The test provisions
the fresh Project through existing production bootstrap before opening the App;
it does not requalify the GUI New Project doorway. Programmatic App input and
eight rendered frames establish the captured behavior, with heavy wrapping in
the narrow pane. Physical-input/HUMAN, assistive-technology and general readability
qualification remain open.

| Ordinary workflow | Assertion / negative control | Proof disposition |
|---|---|---|
| Browse pool/kind; search/filter; open each named kind; navigate dependencies | Typed target/context preserved; no UUID knowledge or authored delta; empty/missing/ambiguous/stale states truthful | Engine query seams exist; complete browser integration pending |
| Inspect Unit/Symbol/Entity/Part and map across gates | Logical/graphic/orderable identities remain distinct; missing/duplicate/ambiguous pins/maps are explicit | Native producers/diagnostics and narrow picker reusable; complete GUI integration pending |
| Inspect Package/Footprint/Padstack with copper/mask/paste/drill | Body/land/process separation; supported geometry faithful; unknown or unsupported basis/geometry not replaced with defaults | Bounded native schema/generator slices exist; systematic materialization and ordinary GUI proof pending |
| Inspect provenance/basis/models/approval/lifecycle/findings | Missing metadata and stale/not-run checks explicit; no certification or approval inferred; no execution or authored delta | Stored metadata/model integrity seams exist; full context GUI proof pending |
| Attach/detach a model or edit attachment metadata; preview/cancel; commit/history; Save/reopen | Correct target/role/format/content/hash; no execution/decryption; invalid or unsupported attachment refuses without partial write; history and reopened references agree | Current Part attachment/blob seams reusable; complete governed all-target GUI workflow pending |
| Propose a review/approval/lifecycle/unknown-basis transition; decline or explicitly accept as human; history/reopen | Approval actor and accepted transition are recorded; unresolved basis obeys existing deviation rules; AI auto-approval refuses for all content; decline has no authored delta | Guarded status semantics inherited; complete ordinary GUI transition/refusal proof pending |
| Choose a complete named Part and inspect its Value/Package/Footprint/map before placement | Established component choices and qualification status remain distinct; incomplete or stale definitions explain their refusal; no per-design map reconstruction or implicit repair | Bounded complete-Part workflow has focused engine and ordinary debug App evidence under `dat-component-first-capture-3btd`; complete browser integration and full qualification remain targets, and prior narrow Symbol/Part-Gate receipts retain their scope |
| Create/edit/clone every kind; preview/cancel; commit; undo/redo; Save/reopen | Correct identity/revision and native transaction; cancel/refusal no write; reopened result agrees | Engine authoring seams exist; ordinary eight-kind GUI proof pending |
| Generate a supported footprint from declared dimensions/basis; inspect copper/process output; cancel or accept proposal; history/reopen | Inputs/basis retained; unsupported families explicit; cancel no write; accepted native history agrees; no universal mask/paste repair | Bounded chip/SOIC engine slices reusable; complete wizard/proposal GUI pending |
| Attempt stale/wrong-writer/invalid-reference or automated direct edit | Actual refusal, no partial source/journal delta; existing proposal boundary retained | Admission/validation seams reusable; complete ordinary refusal coverage pending |
| Review placed update; inspect old/new, map/process diff, affected users/checks; decline/accept/history/reopen | No latest-wins; exact retained graph required; missing history/impact disclosed; accepted propagation canonical | General update workflow pending; frozen physical-pad history is narrower evidence |
| Operate browser, map, forms, preview and findings by keyboard/assistive technology; compare pane sizes | Reachable names/focus, non-color feedback and inherited visuals | Shared checks plus complete ordinary-app/assistive and same-engine/HUMAN frames pending |

**Owner decisions and implementation handoff.** SURFACE-S05 must disposition
browser/detail/editor presentation and the warning/block behavior for nonapproved
or UnknownBasis content, pool/writable-target and conflict behavior, and any
initial implementation breadth without reducing retained targets. Generator
family/basis/naming, placed-impact trigger changes, graph authority promotion,
source access/license and supported conversion scope require their actual
authority separately. PM062 settles presentation and the project-owned target; broader pool/placement
policies and generator defaults remain explicitly deferred. Existing engine
`api/native_write/library*`, resolver/Pool/LibraryGraph, shared authoring/proposal
and configured GUI services are the handoff seams; a new private writer or a
second library database authority would violate the controlling model.

## Schematic GUI Target

The schematic editor target is:

- continuous Design rendering from native schematic state;
- symbols, pins, wires, labels, ports, buses, bus entries, junctions,
  no-connects, hierarchy markers;
- selection and inspector;
- place/move/delete/edit tools;
- net highlighting and ERC finding navigation;
- commit through engine operations.

The historical Phase 1 recovery slice below describes the earlier board-shell
recovery scope. It does not add a board-fidelity prerequisite to the selected
native library/schematic surface planning or change its Frontier authority.

### Schematic Surface Contract — SURFACE-S02

This is the buildable planning candidate for the existing schematic target.
Inherited numbered decisions remain controlling; PM062 dispositions the reviewed
presentation choices after S04 and independent review. This contract itself grants
no implementation, source adoption or seed-library
qualification. Source review is recorded in
`docs/reviews/workflow-delivery-rollout/surface-route-preflight.json`.

**Document and pane composition.** Schematic Design is continuous model space;
Sheet denotes a Publish page in the later Publish workspace brief. Internal
source-shard and hierarchy record names are unchanged. The focused pane identifies
the native document, source definition and occurrence context separately. A
repeated instance must never be silently treated as its source definition or as
another occurrence. Navigator inspection and opening a view are view actions;
authoring requires the current qualified source and writer authority.

The schematic persona inherits PM019/PM021's single window, recursive pane tree,
project navigation, focused-pane Inspector and context controls, real terminal,
and output-only pane Console. Focus determines tools, menus and Inspector data;
layout, camera, Zoom and Stage remain view state. A second projection refreshes
from the same resolved model after a commit. Cross-domain correspondence is
qualified by model identity; names or matching member lists do not establish it.
No detached window, global editor mode or separate schematic undo stack is added.

**Visual composition.** The central pane renders symbols and pins, scalar wires,
labels, ports, buses and entries, junctions, no-connects and hierarchy objects
from native projection data. Selection, preview and findings remain distinct
layers over that projection. The shared camera, grid, snap, hit testing,
selection, measure and Inspector services supply the behavior; the schematic
persona configures their verbs and object presentation. Existing rendering and
token authorities supply stroke, glyph, typography, color and sizing values.
This draft does not derive production values from HTML mockup pixels or
silently restyle imported symbols.

Inherited viewport dispatch is explicit: pointer preview, wheel and Space-primary
pan address the pointer pane; keyboard/menu actions address the focused pane.
The initial click focuses and dispatches together. Escape cancels an active
gesture before leaving Stage or clearing idle selection; capture loss suppresses
an accidental commit. Empty canvas preserves selection. A placed Symbol pin
selects its owning Symbol, not an independently editable pin. Electrical click
granularity and modifier behavior use the shared tooling contract unchanged.
Tool prompts and refusals use PM033's accessible output feedback; persistent
degradation uses the owning banner/Notices surface and ERC findings use the
finding surface. Console is never an input field or a replacement findings log.

The following is the proposed frame coverage for implementation review. It
defines observable content; exact hierarchy-opening choreography and placement
of readiness feedback require the owner disposition below.

| Frame | Content that must be legible | Visual evidence disposition |
|---|---|---|
| Native Design, unselected | Document and occurrence context, active tool, grid/camera context, dirty/check state | Existing schematic-editor study is historical; candidate reconciliation pending |
| Selected object | Shared selection presentation and object-specific Inspector; merely related objects retain baseline appearance | Inherit existing shared selection contract; complete schematic coverage pending |
| Symbol picker / authoring preview | Named native object and origin; pin/unit/gate details and current binding status reachable through shared inspection; placement preview and cancel affordance | Bounded ordinary-app evidence exists; complete context inspection pending; full browser is SURFACE-S03 |
| Refused / pending / stale | Textual reason or pending result without a false success indication | Candidate frame reconciliation and ordinary-app proof pending |
| Tiled, narrow, Zoom and Stage | Focus remains visible; consequential controls and context remain reachable | Shared pane authority inherited; schematic frame/HUMAN qualification pending |
| Net / ERC navigation | Finding, affected qualified objects, currentness and lawful pending/mismatch | Full schematic visual and workflow proof pending |

**Readiness and authoring states.** These are presentation categories over
existing native state, not a new persistence or protocol enum. Visible controls
must use their actual registry binding and expose unavailable actions honestly.
No CLI incantation is a substitute for a manual editor action.

Authoring availability describes the supported command and current binding; it
does not establish library approval, manufacturer-data accuracy, standards
compliance or production-use qualification. Where available, provenance, standards
basis, validation findings and approval status remain separately inspectable.
Missing basis or status is disclosed as unavailable or unknown; this draft
selects no warning/block policy.

| Condition | Available behavior | Required observable result |
|---|---|---|
| No project / loading | Project opening and shell navigation appropriate to that state | No fictitious document or authoring-ready indication |
| Rendered, read-only | Inspect, navigate and use inherited view tools | Authoring unavailable with its actual reason; inspection never writes |
| Native authoring ready | Supported commands for the current document, revision, occurrence and writer | Named target and current binding are visible before mutation |
| Preview | Inspect the proposed local gesture, complete or cancel through the shared tool | Preview does not alter canonical source; cancel leaves source and journal unchanged |
| Commit pending | Present the in-flight result using the existing mutation admission rules | Do not report committed success before the engine result |
| Refused / unresolved / stale | Explain the actual failure and offer applicable navigation or refresh | No partial write, substitute occurrence, invented default or private-writer fallback |
| Completed / history / reopened | Refresh projections, canonical undo/redo and project Save/reopen | Resolved authored result agrees with the journal and persisted native source |

For a selected or candidate Symbol, the manual inspection path identifies its
library object and origin, available pin/unit/gate information, and resolved versus
unresolved/ambiguous Part binding. A Symbol choice does not imply a complete
Part–Package–Footprint–pin-pad mapping. Existing references and unavailable
metadata are shown honestly; browsing or inspection does not repair, rebind,
approve or adopt source. The full library browser remains SURFACE-S03.

Normal component placement must complete one unified choice of electrical
representation, value and physical package/footprint, with qualified pin mapping,
before canvas placement. Reuse a complete component or choose its supported
value/physical variant in the same workflow. The same complete component identity
and physical choice carry into initial PCB transfer. An empty Part pool must not
silently turn that operation into unbound-Symbol placement followed by manual
relationship construction at PCB handoff.

Double-click, Inspector and context Properties expose the same local **Component
Properties**: Reference, Value and Footprint Choose/Change. The real-footprint
chooser accepts a selection and returns it to Properties for Apply, with any
required mapping review. Cancel leaves pending component edits unapplied;
canonical identity, wiring, other instances and normal Undo/Redo are preserved.
Ordinary editing does not require separate Entity/Part/Map authoring. Expert
library editors remain available for their explicit purpose. Existing routed
counterpart changes retain their separate governed update/ECO scope.

The bounded native acquisition capability can select a complete
native Part from a saved native project, previewing gate Symbols, physical
geometry and actual pad-to-pin correspondences before one explicit acquisition.
Identity conflicts or unsupported dependency resources refuse rather than
creating substitutes. Existing provisional Symbols use reviewed Assign Part to
apply the selected Value while keeping their IDs, pins and wires. Initial PCB
review carries the established component choice read-only and refuses library
source drift for a reviewed update. Partial library definitions remain editable;
explicit bare-Symbol and genuinely missing-default legacy workflows keep their
scope. The bounded component-first increment in `dat-component-first-capture-3btd`
landed as `54b4413b` with focused engine and isolated ordinary debug App evidence:
25 stages at 1344×1000 cover the synthetic two-component workflow through Save
and cold reopening with current release CLI/daemon companions. This is development
availability at the recorded candidate, without component-workflow release-GUI
execution, physical/HUMAN input, owner-circuit migration, manufacturer pinout
qualification or full qualification. Approval and the separate reviewed
cross-editor/ECO workflow remain outside this increment.

The historical `dat-single-component-picker-b5xf` source-first picker
(`978f0e4b`) hard-failed owner QA for ordinary placement and readability. Its
bounded synthetic-source prefix, failed cold capture and later targeted checks
remain historical evidence, not renewed QA readiness.

The `dat-jmxm` QA008–011 interaction correction translates the recorded L-H target
`a8a7c8a43469aebabac811856d1af7b34a90d52c8db7d353cdcbbed1e5ba127c`
into focused **Place Component** Search on the captured schematic. Search combines
qualified project Parts with shipped Symbols, preserving complete Part authority
and explicit **schematic-only** Symbol intent. Library management stays separate.
Its ordinary Symbol-only route does not fulfill the governing placement-time
physical choice. Preserve its accepted interaction fixes while correcting that
remaining user-workflow gap; a readable searchable Symbol is not complete
component-selection readiness.
Down enters the results; arrows select/reveal/update preview, PageUp/PageDown and
wheel/native pixel input navigate one continuous list, and Tab visits major
controls. Normal placement has no four-row Previous/Next pages.

QA012 adds owner-approved Enter semantics in the genuine L-H caption
`a475c2e7785614a4ef58d69bc9e3d891de471c720ac370bf0ed6f6af9c533751`
without a layout change. Enter on the selected eligible result runs the existing
Place action and hands off to the captured-schematic cursor ghost after any
required acquisition. The next distinct unmodified, nonrepeat Enter or left-click
uses the existing guarded placement path. Loading/unavailable/stale cases retain
their guards; Enter on Cancel cancels. Outside-canvas Enter places nothing and
leaves the ghost until Escape; coordinates are never fabricated or warped.

Compact identity/type/status rows use measured single-line fitting. Primary text
and input/actions retain the reviewed 16-logical-pixel styling, with smaller
secondary descriptions and badges. Search/footer stay fixed; normal results and
selected preview are adjacent, and narrow results occupy a bounded strip above
the preview. Identity, kind/physical absence and geometry remain visible while
lower details scroll independently. The shared caret metrics remain aligned.
This defines no global text minimum, new preference or WCAG claim.

Actual ordinary GUI creation/Main navigation, first direct resistor input,
Down/Up/Page/wheel/major-control Tab, real Device:R preview/Cancel and real R1
placement/exact history are recorded on the earlier candidate. Canonical source
identities, two pins and four separate acquisition/placement/history records are
checked with the existing CLI. Independent review covers the final rendering
delta; matching finite real-design-copy smoke covers clean long rows and normal/
narrow selection/preview/Cancel. The normal smoke's later resize-fence FAIL stays
recorded; actual corrected 560×720 evidence uses a closed-picker resize/public
size fence before Place. No placement/history replay on the final rendering bits
is claimed. Historical cold Open before Save acknowledgement keeps its original
scope, without a Save-then-second-reopen claim. Exact candidate/evidence bindings
remain in the same task; owner findings stay open for owner recheck. No synthetic
acceptance data, hardware two-finger execution, complete-Part physical case, QoS,
HUMAN or full qualification is claimed. `dat-zyg9` remains separately unresolved.

Finite matching QA012 proof uses a verified copy of an actual GUI-created design
with Device:R definitions already present: menu Enter writes nothing before the
ghost, distinct Enter and left-click commit separate real R2/R3 placements, and
both have exact Undo/Redo. Pool, original R1 and original source stay unchanged;
ghost Escape, outside-canvas Enter and focused Cancel Enter do not place. The held
key interval supplies no latency or quantified repeat-event claim. Missing-
definition acquisition and complete-Part cases are not new runtime proof. The
same task binds independent source/outcome reviews; owner findings remain open.

Existing Symbol-only projects need explicit component definitions for PCB
transfer. L-K originated as the deferred `i89r` target; the separately authorized
QA013 correction implements its bounded recovery through selected-Symbol Assign
Part or an unresolved transfer row. Existing Library authoring retains the exact
saved Unit/Symbol and original Project/pane/document/occurrence/sheet preimage.
Explicit return requalifies current definitions; changed contexts refuse before
restoring focus. Cancelling navigation preserves committed definitions and makes
no assignment. Pending drafts/workers block leaving. Eligible recovery controls
share pointer and Tab/Shift+Tab/Enter behavior with visible focus.

This describes technical capability, not an accepted ordinary assignment UX.
Owner recheck rejected the manual Entity/Part/Map journey and the Reference/Value
dialog with no footprint control. Local Component Properties and normal unified
selection remain required. Corrected L-H/L-K target SHA-256
`185d77bb8145ca6133c82eb18393bb852756e4e9d634a07b1cfa741ef25b4267`
has distinct source and normal/narrow pixel review and bounded PM acceptance
against that requirement. The earlier graph-oriented recovery presentation
retains its historical scope. Native implementation and ordinary real-data
workflow verification remain pending; target acceptance establishes no runtime
readiness or owner QA acceptance.

Owner preview correction (2026-11-20, `dat-component-preview-inspection-c29j`)
supersedes the small L-H/L-K preview allocation: the electrical Symbol and actual
Footprint receive persistent visual priority while configuration controls scroll
below. Each preview uses shared viewport zoom, pan and Fit. Show electrical pin
names together with their source numbers and display actual footprint pad
numbers; generic package geometry never supplies inferred B/C/E roles. Keep
process status and refusal detail below the geometry, and preserve explicit
mapping, review, Cancel and canonical placement/history behavior. The earlier
target hashes above retain their historical scope; this delta changes inspection
presentation, not engineering or import authority. Runtime proof belongs to the
bounded task, not an implied full-library or accessibility acceptance.

The real GUI case explicitly chooses the installed `R_0603_1608Metric` source,
authors a named Part with empty manufacturer/MPN and nonempty value, and confirms
both numbered pin/pad mappings and the Part default. Existing orderable metadata
and physical graph/revision guards remain. Separate Library commits, assignment
Proposal, source preparation and transfer create one R1 package/two real pads
with canonical pad 1→VCC / pad 2→GND relationships. Assignment preserves the old
R1 pins/pose/wiring; both assignment and transfer Undo/Redo and Save ACK pass.
The board capture follows public Fit to Board. Package-inspection captures are
not visual pad-net proof; the net correspondence is canonical model evidence.
No cold reopen, starter bundle/provider approval, manufacturing, HUMAN, full
qualification or owner QA013 closure is claimed. Existing S05/general ECO and
unanswered first-party starter-content boundaries remain unchanged.

The subsequent bounded Reference/display Value revision implementation
(`dat-schematic-pcb-revision-loop-cf5t`, study S-P) is separate from initial
transfer. In the existing root-schematic transfer review, **Review PCB
reference/value changes** opens the shared inline Proposal review in the same
captured schematic context. Each qualified existing one-to-one counterpart
shows read-only Part/Footprint identity and both old/new fields, including
unchanged fields. Acceptance updates only board Reference/display Value;
placement, physical choice, pads, nets and routes remain unchanged. Review and
dismissal write no design changes. Apply/Tab requires complete, current, ready
content with the fields and acceptance hint visible together; insufficient fit
withholds acceptance, and Esc dismisses. Stale or ambiguous sources, topology or
physical-library revision changes, and unsupported hierarchy refuse without
writes. Development availability has focused engine, renderer and protocol
checks plus a separately reviewed isolated 14-step ordinary App workflow:
Reject, Apply with pending dismissal, Undo/Redo and Save/cold reopening, with
unchanged pads and routes. The App proof uses a synthetic project, programmatic
input and a debug App with matching release CLI/daemon companions. The S-P
study remains the synthetic visual target; native captures cover the normal
review and cold result. This does not claim release-GUI execution, physical/HUMAN
input, owner-project migration, general ECO, library adoption, component
addition/removal or full qualification. The broader revision-loop task remains
open beyond this bounded increment.

The bounded connectivity-revision development implementation (`cf5t`, study S-Q)
carries an authored root-sheet pin reassignment between existing stable
board-correspondent nets into an explicit PCB correspondence review. The existing
transfer card's **Review PCB connectivity changes** control opens the shared
inline Proposal in the same captured context. It shows every changed terminal's
recorded old/new pad and logical/board net assignments, read-only physical
identity, retained Track/Via/Zone identities, and source-bound contact or fill
unavailability. A conservative potentially affected set must disclose its scope;
unknown contacts are not complete physical connectivity or current fill.
Acceptance requires complete current pin/pad and physical-source qualification
and a complete visible review with its warning and action hints. It changes only
the reviewed correspondence; physical placement and identities stay fixed, and
tracks, vias and zones retain their geometry and net assignments. Explicit
refill, DRC and manual routing repair remain necessary. Source-stale, ambiguous or
unsupported requests refuse without design writes. The independently reviewed
16-step isolated ordinary App workflow covers complete review, Reject/Apply,
pending dismissal, completion feedback, correspondence history and Save/cold.
Separate public native repair/refill and Connectivity-only checks do not prove
GUI routing or a full clean DRC. Focused shared history proof restores the exact
recorded native fill source and original basis; availability remains truthful,
and explicit refill supplies current evidence when needed. The debug App uses
programmatic input and qualified release companions in owned Weston/XWayland,
not a release-GUI or native-Wayland qualification. General ECO, library adoption,
net lifecycle, repeated/hierarchical updates, HUMAN, owner-project migration and
full PCB qualification remain outside this bounded delivery.

**Command and mutation boundary.** Menus, tool palettes, shortcuts and command
palette use the existing application registry. The target families remain native
Symbol placement, transform and heterogeneous deletion; Wire creation; label
and marker kinds; port creation/editing; Bus/member/entry authoring; symbol fields;
and ERC inspection/waiver flows. Listing a target family does not claim a GUI
binding exists. Unsupported bindings remain visible with an honest disposition
in `DATUM_GUI_MENU_BINDINGS.md`; implementation must reconcile that ledger.

A supported local manual gesture uses the native operation builder, typed
OperationBatch, engine commit/journal and resolver refresh. Preview and cancel
must not acquire private write powers. Canonical history owns undo/redo; Save is
project-scoped persistence, not a competing shard writer. Automation, broad batch,
cross-domain and review-required changes retain the existing proposal boundary.
ERC inspection is read-only; waiver mutation retains its governed authority.
The authoring contract's updated journaled-operation grounding and final PM053
identity amendment control contradictory older no-undo/no-hierarchy summaries.
Those summaries remain explicit SURFACE-S04 reconciliation items.

**Electrical context.** Inspectors and finding navigation expose stable native
Net identity and occurrence-qualified relationships. PM053 C01–C03 governs
lawful pending and mismatch states, read-only identity resolution and Bus
declarations. A Bus has no board projection. Equal names, geometry or member sets
cannot create correspondence. Findings disclose the revision they describe and
must not imply a check is current after the authored model changes.

**Accessibility.** Consequential controls have discoverable names and keyboard
operation through the shared shell/tool contracts. Focus remains visible through
pane switching, narrow layouts, Zoom and Stage. Binding, severity, pending and
refusal information uses text or icons as well as color. The implementation
inherits token scaling, contrast and reduced-motion requirements. Keyboard and
assistive-technology qualification must cover the ordinary application; widget
unit tests and screenshots alone do not establish it.

**Delivery and conformance.** Existing receipts may be reused only within their
recorded scope. The first Symbol/Wire and isolated Move proofs use synthetic
native test data; they do not establish an approved production seed library.
No full surface, physical-input, assistive-technology or HUMAN acceptance is
asserted by this draft. The matrix names the required workflow and proof home;
future execution must attach actual evidence rather than mark a prose target PASS.

| Ordinary application workflow | Required assertion / negative control | Evidence or future proof home |
|---|---|---|
| Open native Design; navigate source and repeated occurrence; tile with Board; switch focus; Zoom/Stage | View actions have no authored delta; focus owns tools/Inspector; occurrence remains qualified | Shared pane/focus checks plus schematic integration and HUMAN frames, pending |
| Pick named Symbol; preview/cancel/place; Wire from pin through vertices to pin; undo/redo; Save/reopen | Cancel writes nothing; one completed gesture uses normal canonical history; reopened result agrees | `native-schematic/first-symbol-wire-delivery.json` and `independent-review.json`, bounded existing evidence |
| Inspect candidate and placed Symbol library context | Origin and available pins/units/gates are inspectable without UUID knowledge; missing metadata and unresolved/ambiguous bindings remain explicit; approval/basis/findings differ from command readiness; inspection has no authored delta | Narrow-picker evidence only at its recorded scope; shared Inspector/library-context integration and unavailable-state proof pending |
| Select isolated Symbol; Move preview/cancel/commit; history; Save/reopen | Exact origin/pins/bindings move together; connected, repeated, ambiguous and positioned-owner cases retain current refusal | `native-schematic/symbol-move-delivery.json` and `symbol-move-delivery-review.json`, bounded existing evidence |
| Attempt unsupported, unresolved-binding, stale-revision or wrong-writer edit | Actual reason is visible; source and journal remain unchanged; no false pending success | Native admission/protocol checks and ordinary GUI refusal integration, remaining coverage pending |
| Inspect Net/Bus and navigate ERC finding | PM053 qualified identity; pending/mismatch honest; no fabricated Bus board identity; revision currentness visible | Identity/check producer tests plus schematic integration, pending |
| Operate picker, tools, Inspector and findings by keyboard/assistive technology | Reachable controls, meaningful labels, visible focus, non-color feedback and reduced motion | Shared accessibility checks plus ordinary-app qualification, pending |
| Compare normal/narrow/tiled/Zoom/Stage, preview and refusal frames | Controlling tokens and inherited shell/selection agree; no clipping or false readiness | Same-engine regression frames plus owner HUMAN visual disposition, pending |

Evidence paths in this matrix are relative to
`docs/reviews/workflow-delivery-rollout/`. Implementation seams are the existing
native schematic projection/loading, authoring protocol, shared selection and
runtime native-edit owners identified by the SURFACE-S01 inventory. Extend those
owners under a bounded execution grant; do not introduce parallel editor services.

**Owner disposition and visual reconciliation.** SURFACE-S05 must settle the
candidate hierarchy/occurrence discovery and opening presentation, readiness and
refusal presentation across pane sizes, unsupported-family presentation and
initial implementation breadth, and the library-browser integration/warning
presentation after SURFACE-S03. It must record actual visual/product acceptance
and select any implementation successor explicitly. Retained target families
cannot be silently reduced. Expanded connected/repeated transforms, new commit
classes, library source adoption, standards thresholds or new mechanisms require
their actual owner/numbered-decision authority separately.

Claude's bounded prototype reconciliation is: review the schematic-editor
study's historical Sheet labels and navigation region against continuous Design
and qualified occurrence context; provide native readiness/refusal/pending and
preview frames; verify focus/Inspector/Console in narrow and tiled states. Preserve
PM019/PM021, shared selection and Publish distinctions. This is a requested review
outcome, not permission to choose new owner-reserved semantics or a claim that
HTML has been changed. The historical study remains evidence at its recorded
scope until its owning visual lane and owner disposition are complete.

## PCB GUI Target

The PCB editor target is:

- board rendering and layer appearance;
- selection/inspector over components, pads, tracks, vias, zones, text, outline,
  dimensions, rules, and findings;
- move/align/distribute, route track, place via, place text, zone tools;
- undo/redo through journal;
- DRC/check integration;
- manufacturing visibility.

The bounded Route/Zone target configures shared authoring through the focused
pane's Inspector. A clicked Pad determines the route Net; the current conductive
layer and explicit or persisted preferred width remain visible. Persisted
clearance feedback must disclose unavailable measurements and board-edge checks.
Zone authoring requires explicit Net, priority and connection intent; finishing
its boundary and explicitly filling it are separate actions. Current Filled,
verified empty, Stale and Unsupported evidence remain distinct. The native
Route/Zone GUI controls are delivered with independently accepted ordinary
application proof under `dat-practical-pcb-design-3qbp`; full qualification
remains open.

Native deletion of one current authored PCB Track now configures the shared
Delete action for the Board persona. Existing menu/key/Delete-tool dispatch
captures the current project, view, source, model revision and journal tip and
uses the canonical native worker. Stale, pending, locked, hidden, grouped or
unsupported GUI targets refuse without sending a command to the terminal;
imported compatibility and other deletion families are unchanged. Obsolete
copper can be removed while complete connectivity or current fill is unavailable.
The independently reviewed 62-step isolated ordinary App repair workflow covers
two menu and two Delete-tool canvas deletions, duplicate pending suppression,
unsupported-target refusal, four GUI replacement route chains/six segments,
explicit refill, fill Undo/Redo, current persisted DRC and Save/cold reopening.
The public native fixture setup supplies project units and accepts the prior
schematic net revision; earlier review proof retains its original scope. This
uses a debug App and qualified release companions with programmatic input; it
is not physical X-key/HUMAN, release-GUI, owner-project, full clean-DRC or full
PCB qualification. The broader practical PCB goal remains open.

The bounded board-outline target defines or replaces one closed simple board
polygon through the same focused Inspector draft: board-wide Edge.Cuts scope
with no copper-layer or Net input, shared grid/snap and project units,
Finish/Enter closing the last edge and Escape/Cancel preserving the current
outline. An invalid draft is refused with its reason and stays editable; a
valid Finish is one undoable atomic replacement, and a changed source never
writes. Route and zone Fill currently support rectangular outline geometry
only — disclosed, not solved. The reviewed study describes these target
controls; the native outline GUI implementation exists with bounded ordinary
application proof recorded under `dat-practical-pcb-design-3qbp`, while final
landing and the normal GUI refresh remain pending and full qualification
stays open.

Phase 1 proves rendering and shell usability before broader editing.

## Manufacturing And Checks Target

Checks and manufacturing are first-class GUI surfaces.

Required target capabilities:

- run checks from visible commands;
- inspect findings and affected objects;
- navigate from finding to canvas object;
- waive/deviate through governed flows;
- list output jobs;
- generate/validate/compare artifacts;
- view artifact files and projection proofs;
- see whether outputs are current with the active model revision.

The Tier E supervision snapshot may contribute status data, but primary GUI
surfaces should speak EDA language, not implementation telemetry.

## Phase 1 Recovery Slice

Phase 1 is **Application Shell + Board Render Fidelity**.

Deliverables:

1. real top menu and application command structure;
2. project/document load path visible from the shell;
3. board fixture opens from the GUI;
4. board rendering fidelity sufficient for human recognition;
5. layer/appearance controls for the accepted fixture subset;
6. selection and inspector over rendered board objects;
7. real terminal tab remains available but no AGENTS dock as a separate lane;
8. screenshot-golden and human-review acceptance path.

Phase 1 explicitly excludes:

- full schematic editor;
- full PCB editing;
- full library editor;
- new assistant surface;
- new backend domain work not needed to render the fixture honestly.

## Human Acceptance

Every GUI implementation milestone must produce one or more of:

- running GUI session for owner review;
- screenshot set from canonical fixtures;
- visual-diff report;
- explicit known-gap list.

A milestone is not complete until the human review result is recorded in the
work item or progress update.

## Governance

This spec is governed by decision 019 and classified in
`specs/spec_governance_manifest.json`.

Implementation that changes GUI product shape must update this spec and
`specs/PROGRESS.md` in the same change. Implementation that changes code
surface shape may also require a spec parity inventory, but this planning spec
does not add one by itself.


## Shared library asset specification target

[PM066](../decisions/PRODUCT_MECHANICS_066_SHARED_ENGINEERING_LIBRARY.md) and
[SHARED_LIBRARY_ASSET_SPEC](../../specs/SHARED_LIBRARY_ASSET_SPEC.md), SL-002,
SL-023 and SL-030–034, govern the shared Library Editor workflow target. Preserve
preceding component-first selection, local Properties, pending Apply/Cancel and
QA013 target/current distinctions. Library history, provenance and semantic diffs
are inspectable when needed; ordinary placement does not require governance
ceremony. Personal usage/search telemetry is outside the asset model. New history
or contribution layouts still require independently reviewed visual authority;
this amendment changes no existing prototype, pixel acceptance or runtime claim.

### Local revision controls — bounded implemented paths

[Library study L-L](prototypes/library-surfaces-study.html#L-L) defines the local
controls within `dat-library-local-revision-adoption-v6ya`: explicit forward-only
format-2 empty baseline, honest source-baseline/candidate recording, authored
change summary, exact revision/provenance details, and review followed by guarded
Project adoption. Candidate save is separate from active materialization; cancelling
an update retains any separately saved candidate. Stale/missing/unsupported impact
refuses without a hidden retry. Long exact identities remain inspectable in the
existing scrollable details. Ordinary local history does not require formal
project document control or confer publication, rights or approval.

The L-L visual/semantic target has independent review. Native local controls and
focused real-data runtime proof now cover deliberate Footprint pad-position and
Padstack width adoption into both existing users, preserving their identities,
poses, copper and electrical meanings. Settled Undo/Redo, explicit Save and cold
reopen retain the adopted state. A network-isolated cold run shows both users
Current, persists a CheckRun and opens a subsequent Padstack draft/preview without
reopening the Project; Cancel adds no authored change. That CheckRun reports
three findings and supplies no clean-DRC or manufacturing acceptance.

Separate current QA013 corrective proof shows ordinary R1 Properties with 10k,
standard installed 0805 choice and explicit pin/pad confirmation, initial PCB
transfer, whole-transfer Undo/Redo, Save and exact cold persistence. Double-click
of the loaded Footprint result returns its pending choice to the same R1 form;
Cancel preserves the project. Retained Place/picker/wire evidence keeps its own
candidate scope. These agent-driven observations do not overwrite historical
owner QA failures or constitute owner acceptance. QA013 remains not ready pending
PM integration and readiness disposition.

The existing L-H/L-K requirements and retained L-I general placed-update scope
are unchanged. Full qualification, general routed-board ECO, public contribution
and publishing, publisher/source-rights decisions and migration remain unfinished.
Source review and static frames alone are not runtime delivery.
