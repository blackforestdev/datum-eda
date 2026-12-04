# Engine Specification

## 0. Product-Mechanics Integration And Migration Target

Status: **Target**, unless explicitly labeled **Current implementation** or
**Compatibility**.

This section is the front-loaded target substrate for implementing the new
Datum product-mechanics scope. It integrates the readiness conclusions from
`docs/audits/scope-integration/DATUM_SCOPE_INTEGRATION_READINESS_AUDIT.md` and the shared tool contract
from `docs/contracts/AI_CLI_MCP_TOOL_SURFACE.md`.

The existing `Board`, `Schematic`, KiCad import/write-back, and per-method
engine APIs later in this spec remain truthful descriptions of the current
implementation and compatibility surface. They are not the target authority
model. New implementation work must route toward the substrate below.

### 0.1 Status Labels

- **Target**: desired product-mechanics contract and implementation direction.
- **Current implementation**: what the code implements today and tests may
  depend on.
- **Compatibility**: legacy/import/export/API behavior retained while the
  target substrate lands.

### 0.2 Target Authority Model

Datum has one canonical resolved `DesignModel`. Schematic, PCB, library,
rules, checks, proposals, transactions, manufacturing, artifacts, and
provenance are projections or partitions of that model, not independent
authorities.

```rust
pub struct DesignModel {
    pub project_id: Uuid,
    pub model_revision: ModelRevision,
    pub objects: HashMap<ObjectId, DomainObject>,
    pub component_instances: HashMap<ObjectId, ComponentInstance>,
    pub net_anchors: HashMap<NetId, NetAnchor>,
    pub relationships: HashMap<ObjectId, Relationship>,
    pub variants: HashMap<ObjectId, VariantOverlay>,
    pub output_jobs: HashMap<ObjectId, OutputJob>,
    pub output_job_runs: HashMap<Uuid, OutputJobRun>,
    pub artifact_runs: HashMap<Uuid, ArtifactRun>,
}

pub struct ProjectResolver {
    pub project_root: PathBuf,
    pub manifest: ProjectManifest,
    pub shard_index: Vec<SourceShardRef>,
}
```

The `ProjectResolver` is engine-owned. It assembles one in-memory
`DesignModel` from deterministic source shards, validates references, computes
derived caches, and marks stale projections. Shards are persistence
partitions, never authority boundaries. A schematic sheet shard, board shard,
relationship shard, variant shard, manufacturing-plan shard, transaction
journal shard, artifact metadata shard, or import-map shard can own source
bytes, but none can make facts authoritative without resolution into the
`DesignModel`.

### 0.2.1 Project Working Units And Exact Input

Status: **Current implementation** for UNIT-I03B production-candidate scope.

Canonical geometry remains signed integer nanometers. The engine-owned Units
service parses checked decimal/scientific scalar-with-unit input, formats typed
quantity projections, resolves per-quantity units and precision, and returns
typed provenance or refusal without consulting GUI state. `UnitsProfile` is an
eight-descriptor value schema. Global Preferences owns defaults copied once at
Project creation; `ProjectDisplayUnits` and its immutable itemized seed receipt
are the only Working Units authority for an existing Project. Project changes
use the guarded journal operation path, are undoable, and do not rewrite board
or schematic geometry.

GUI Project fields bind an immutable-at-edit `ResolvedUnitsProfile` snapshot
and named quantity/field context. CLI and MCP retain exact integer `_nm`
compatibility and expose the same additive resolver for either a canonical
integer or a mutually exclusive expression. An explicit suffix is
profile-independent; a bare scalar requires complete explicit context.
Interchange adapters retain their format-owned grammar and delegate only exact
checked conversion, never display Preferences.

### 0.3 Source Shards As Persistence Partitions

Target shard classes:

- Project manifest: project identity, schema/storage versions, shard index,
  accepted transaction tip, active variants/output contexts.
- Electrical sheets: authored schematic presentation and electrical intent.
- Physical boards: authored board implementation, not full project truth.
- Library bindings: project-local part/package/symbol/footprint/pad-map
  bindings and pinned reusable library revisions.
- Relationships: authored cross-domain relationship records and accepted
  deviations, partitioned by stable owner identity.
- Rules/check basis: rules, constraints, standards/process basis, waivers, and
  deviation records.
- Variants: sparse authored overlays over stable object identity.
- Manufacturing plans and output jobs: authored production and artifact
  generation recipes.
- Import Map: imported-source provenance keyed by `import_key`.
- Transactions: append-only journal and durable undo/redo cursors. In an attached native Project editor the engine accepts each gesture into working history. Explicit Save publishes the captured history and cursor under [PM072](../docs/decisions/PRODUCT_MECHANICS_072_PROJECT_WORKING_SESSION_SAVE.md).
- Artifact metadata: generated-output manifests keyed to revisions.
- Derived caches: resolved connectivity, relationship status, zone fills,
  check runs, and manufacturing projections. These are cache/report state, not
  source authority.

### 0.4 Identity And Revision Substrate

All authored source-domain objects have a persisted stable `ObjectId`.
For the first target slice, `ObjectId = Uuid` on the wire. Identity is never
derived from file path, reference designator, display name, net label, array
order, sheet id, board id, or canvas position.

```rust
pub type ObjectId = Uuid;
pub type NetId = Uuid;

pub struct ObjectRevision(pub u64);
pub struct ModelRevision(pub String); // deterministic sha256 over object revisions + accepted transaction tip

pub struct RevisionedRef {
    pub object_id: ObjectId,
    pub object_revision: ObjectRevision,
}
```

Transactions are the sole producer of `ObjectRevision` and `ModelRevision`.
An object revision is a monotonic per-object `u64` bumped by the transaction
that changes that object. The model revision identifies the resolved project
state after applying accepted transactions and resolving all source shards.
Derived caches, proposals, check runs, artifacts, and query envelopes must
record the `model_revision` and relevant input object revisions they used.

### 0.5 Component, Net, And Relationship Identity

`ComponentInstance` is the canonical electrical-to-physical join. It replaces
reference-designator or name matching for cross-domain identity.

```rust
pub struct ComponentInstance {
    pub id: ObjectId,
    pub part_ref: Option<ObjectId>,
    pub placed_symbol_refs: Vec<ObjectId>,
    pub placed_package_refs: Vec<ObjectId>,
    pub object_revision: ObjectRevision,
}

pub enum NetAnchorKind {
    Label(ObjectId),
    WireEndpoint { wire: ObjectId, endpoint_index: u8 },
    Pin(ObjectId),
    Explicit(ObjectId),
}

pub struct NetAnchor {
    pub net_id: NetId,
    pub anchor: NetAnchorKind,
    pub derived_from_model_revision: ModelRevision,
}
```

A `NetId` is stable across rename and deterministic across split/merge through
`NetAnchor`. The resolver binds each resolved connectivity group to a `NetId`
through surviving or re-derived anchors. Display net names are properties, not
identity.

Relationships are split into authored records and derived resolver status.

```rust
pub struct Relationship {
    pub id: ObjectId,
    pub kind: RelationshipKind,
    pub from: Vec<RevisionedRef>,
    pub to: Vec<RevisionedRef>,
    pub authored_intent: Vec<AuthoredIntentRecord>,
    pub object_revision: ObjectRevision,
}

pub enum RelationshipKind {
    ImplementedBy,
    BoardOnly,
    SchematicOnly,
    ReverseEngineered,
    Pending,
    Mismatch,
}

pub enum DerivedRelationshipStatus {
    Implemented,
    PendingImplementation,
    UnresolvedMismatch,
}

pub enum AuthoredIntentRecord {
    LayoutDeviation { rationale: String, accepted_by: String },
    AcceptedDeviation { rationale: String, accepted_by: String },
    Waiver { waiver_id: ObjectId },
}

pub enum DerivedVariantPopulation {
    Applicable,
    NotApplicableForVariant,
}
```

`RelationshipKind` is authored source state. `DerivedRelationshipStatus` and
`DerivedVariantPopulation` are resolver outputs; they may be cached or stamped
into reports/artifacts, but no operation may persist them as relationship
authority. `ReverseEngineered` is a `RelationshipKind`, not a second deviation
axis. Import confidence, source basis, and repair history live in Import Map
and provenance metadata.

### 0.6 Sparse Variant Overlays

Variants are sparse overlays keyed by stable object identity. Switching
variants composes the overlay over the base `DesignModel`; it must not write
base objects or persist derived applicability values.

```rust
pub struct VariantOverlay {
    pub id: ObjectId,
    pub name: String,
    pub base_model_revision: ModelRevision,
    pub variant_revision: ObjectRevision,
    pub fitted: HashMap<ObjectId, FittedState>,
    pub relationship_overrides: HashMap<ObjectId, RelationshipOverride>,
    pub property_overrides: HashMap<ObjectId, serde_json::Value>,
}

pub enum FittedState {
    Fitted,
    Unfitted,
}
```

Variant overlays are invalidated by `model_revision` and
`variant_revision`. `NotApplicableForVariant` is derived from overlay,
option-link, and scope resolution and must never be stored as source
relationship status.

### 0.7 Import Map And Provenance

Imported identity resolves through an Import Map shard keyed by `import_key`,
not by `source_hash`.

```rust
pub struct ImportMapEntry {
    pub import_key: String,
    pub object_id: ObjectId,
    pub source_tool: String,
    pub source_path: Option<PathBuf>,
    pub source_object_ref: Option<String>,
    pub source_hash: Option<String>, // evidence only, never identity
    pub provenance: ImportProvenance,
}
```

Deterministic source UUIDs from KiCad/Eagle/importers are seeds and evidence.
They are not Datum identity once imported. Re-import and repair workflows must
reuse Datum `ObjectId`s by `import_key` and record unknown-basis markers when
source evidence is incomplete.

### 0.8 Operations, Proposals, Transactions, And Commit

All mutation surfaces emit typed operations over `ObjectId`s and revisions.

```rust
pub enum Operation {
    CreateObject { object: DomainObject },
    UpdateObject { id: ObjectId, expected_revision: ObjectRevision, patch: serde_json::Value },
    DeleteObjects { ids: Vec<ObjectId> },
    BindComponentInstance { component_instance_id: ObjectId, refs: Vec<ObjectId> },
    UpdateRelationship { relationship_id: ObjectId, patch: serde_json::Value },
    UpdateVariantOverlay { variant_id: ObjectId, patch: serde_json::Value },
    SetOutputJob {
        output_job_id: ObjectId,
        previous_output_job: serde_json::Value,
        output_job: serde_json::Value,
    },
    SetManufacturingPlan {
        manufacturing_plan_id: ObjectId,
        previous_manufacturing_plan: serde_json::Value,
        manufacturing_plan: serde_json::Value,
    },
    SetPanelProjection {
        panel_projection_id: ObjectId,
        previous_panel_projection: serde_json::Value,
        panel_projection: serde_json::Value,
    },
    SetComponentSide {
        package_id: ObjectId,
        layer: i32,
    },
}

pub struct OperationBatch {
    pub id: Uuid,
    pub operations: Vec<Operation>,
    pub prepared_against: ModelRevision,
    pub provenance: OperationProvenance,
}

pub struct Proposal {
    pub id: Uuid,
    pub batch: OperationBatch,
    pub rationale: String,
    pub affected_objects: Vec<ObjectId>,
    pub checks_run: Vec<Uuid>,
    pub status: ProposalStatus,
}

pub struct Transaction {
    pub id: Uuid,
    pub parent_transaction_ids: Vec<Uuid>,
    pub batch: OperationBatch,
    pub affected_objects: Vec<RevisionedRef>,
    pub resulting_model_revision: ModelRevision,
    pub inverse_batch: Option<OperationBatch>,
}
```

There is exactly one mutation gateway:

```rust
pub fn commit(batch: OperationBatch) -> Result<Transaction>;
```

`commit()` validates expected object revisions and prepared-against model
revision, applies the batch to the resolved model in memory, stages touched
source-shard bytes, fsyncs the staged bytes, appends one `TransactionRecord`
to the journal and fsyncs it as the commit point, atomically renames staged
shards into place, then fsyncs containing directories. On project open,
recovery replays or rolls back the journal tail so the resolver only opens a
state produced by a committed transaction; otherwise it enters recovery mode.

Manual local visible edits may direct-commit by policy. AI/assistant,
import-repair, checker, high-risk, destructive, batch, and cross-domain edits
must produce a `Proposal` first and apply only after acceptance. Undo and redo
are compensating `OperationBatch` transactions through the same `commit()`;
there are no per-domain private undo/redo paths.

PM057 D2-H1 governs the bounded same-binding package/ComponentInstance/affected-Net
materialization compensation. Restore immutable recorded semantic snapshots and
append canonical compensating operations with monotonic touched revisions and
only its explicit local-reference metadata allowlist rebased to the validated
complete final graph. Validate recorded semantics and actual current preimages
before rebasing; record the inverse of the actual compensation for redo. Historical
records, IDs, library pins and unrelated bytes remain unchanged. Strict current
queries and stale/foreign refusal remain required. This is governing target
behavior; the cross-probe implementation/history proof is still pending.

Current native board operation vocabulary includes exact-payload create,
replace, and delete coverage for authored board pads, tracks, vias, nets,
netclasses, dimensions, text, and keepouts where the current product surface
exposes those object families. `build_align_board_packages` computes
align/distribute batches over placed board packages and emits multiple
`SetBoardPackagePosition` operations into one guarded `OperationBatch`, so the
user-visible align action has one journal transaction and one undo step. Track
and via replacement is represented as `SetBoardTrack` and `SetBoardVia`: the
operation preserves object identity, bumps the object revision, stages the
replacement board shard value through the journal, and captures a same-kind
inverse operation for undo/redo.
Component side changes are represented as `SetComponentSide`: the operation
updates the package side, mirrors owned authored pads and persisted
legacy unbound `component_pads` across the package origin on X, swaps
side-sensitive pad layer arrays, mirrors pad rotation, and captures a same-kind
inverse for undo/redo. PM057 bound materializations retain frozen local geometry;
read-only physical projection applies the placement-side reflection instead.
On each declared copper layer the manufacturing projection uses the resulting
physical pose and exact flash aperture. Source-bound cardinal obrounds and
rounded rectangles retain their corner geometry through inspection and
comparison. Unbound legacy curved-pad output retains its explicit refusal.

### 0.9 Zone And ZoneFill Honesty

`Zone` is authored boundary state. `ZoneFill` is derived projection state.
Copper checks and manufacturing exports may treat zone copper as real only
when a current `ZoneFill{Filled}` exists for the relevant model/projection
revision.

```rust
pub enum ZoneFillState {
    Filled,
    Unfilled,
    Stale,
    Unsupported,
}

pub struct ZoneFill {
    pub zone_id: ObjectId,
    pub state: ZoneFillState,
    pub source_zone_revision: ObjectRevision,
    pub model_revision: ModelRevision,
    pub islands: Vec<Polygon>,
    pub provenance: Option<ImportProvenance>,
}
```

Native unfilled/stale/unsupported zones emit no copper plus a hard
`CheckFinding` for fabrication/manufacturing contexts. Imported filled zones
may preserve source-tool islands as imported copper compatibility data, while
native `ZoneFill` records remain generated evidence with provenance, not
authored board truth. Exporting an authored zone boundary polygon directly as
copper is forbidden target behavior and gated at the projection boundary.

Persisted `ZoneFill` records are generated evidence, not authored source.
CLI/MCP `fill_zones` producers persist them through journaled generated-evidence
`SetZoneFill` operations with inverse `DeleteZoneFill`/restore behavior so undo,
redo, and replay preserve the generated-evidence lifecycle. CLI code must not
write `.datum/zone_fills` directly with `write_canonical_json`,
`std::fs::write`, or local deterministic JSON helpers. The low-level
`persist_zone_fill` helper remains only for engine-owned generated-evidence
fixtures/imported evidence paths.

### 0.10 Artifacts, Output Jobs, Checks, And Findings

`PanelProjection`, `ManufacturingPlan`, and `OutputJob` are authored source
state. Generated files and job executions are derived evidence with
metadata/logs, never design authority.

```rust
pub struct PanelBoardInstance {
    pub board: ObjectId,
    pub x_nm: i64,
    pub y_nm: i64,
    pub rotation_deg: i32,
}

pub struct PanelProjection {
    pub id: ObjectId,
    pub name: String,
    pub board_instances: Vec<PanelBoardInstance>,
    pub object_revision: ObjectRevision,
}

pub struct ManufacturingPlan {
    pub id: ObjectId,
    pub name: String,
    pub board_or_panel: ObjectId,
    pub variant: Option<ObjectId>,
    pub prefix: String,
    pub object_revision: ObjectRevision,
}

pub struct OutputJob {
    pub id: ObjectId,
    pub name: String,
    pub include: Vec<ArtifactKind>,
    pub prefix: String,
    pub output_dir: Option<PathBuf>,
    pub board_or_panel: ObjectId,
    pub variant: Option<ObjectId>,
    pub manufacturing_plan: Option<ObjectId>,
    pub object_revision: ObjectRevision,
}

pub struct ArtifactMetadata {
    pub artifact_id: Uuid,
    pub kind: ArtifactKind,
    pub project_id: Uuid,
    pub model_revision: ModelRevision,
    pub output_job: Option<ObjectId>,
    pub variant: Option<ObjectId>,
    pub generator_version: String,
    pub output_dir: Option<PathBuf>,
    pub files: Vec<ArtifactFile>,
    pub production_projections: Vec<ArtifactProductionProjection>,
    pub validation_state: ArtifactValidationState,
}

pub struct ArtifactFile {
    pub path: PathBuf,
    pub sha256: String,
}

pub struct OutputJobRun {
    pub run_id: Uuid,
    pub output_job: ObjectId,
    pub run_sequence: u64,
    pub project_id: Uuid,
    pub model_revision: ModelRevision,
    pub status: OutputJobRunStatus,
    pub artifact_id: Option<Uuid>,
    pub exit_code: Option<i32>,
    pub provenance: Option<OutputJobRunProvenance>,
    pub log: Vec<OutputJobLogEntry>,
}

pub struct ArtifactRun {
    pub run_id: Uuid,
    pub artifact_id: Uuid,
    pub run_sequence: u64,
    pub project_id: Uuid,
    pub model_revision: ModelRevision,
    pub status: OutputJobRunStatus,
    pub exit_code: Option<i32>,
    pub provenance: Option<OutputJobRunProvenance>,
    pub log: Vec<OutputJobLogEntry>,
}

pub struct OutputJobRunProvenance {
    pub launcher: OutputJobRunLauncher,
    pub terminal_session_id: Option<String>,
    pub terminal_context_path: Option<PathBuf>,
    pub project_root: Option<PathBuf>,
    pub source_revision: Option<String>,
}

pub enum OutputJobRunLauncher {
    GuiTerminal,
}
```

`ArtifactKind` currently includes `gerber_set`, `manufacturing_set`, `bom`,
`pnp`, and `drill`. `gerber_set` covers the CAM Gerber bundle only;
`manufacturing_set` covers the full fabrication/assembly output projection
including BOM, PnP, drill CSV, Excellon drill, and Gerber files. The finer
`bom`, `pnp`, and `drill` kinds expose those production families as
independently addressable generated artifacts.

Artifact generation uses one projection/oracle per run: generate, manifest,
validate, compare, and inspect must answer from the same model revision,
output job, variant, and generator version. BOM/PnP rows are keyed by
`ComponentInstance`, never reference string.

Checks are read-only derived work over revisions. Persisted check results are
evidence, not source authority.

```rust
pub struct CheckRun {
    pub id: Uuid,
    pub model_revision: ModelRevision,
    pub projection_revision: Option<ModelRevision>,
    pub checker_version: String,
    pub profile: String,
    pub status: CheckRunStatus,
    pub findings: Vec<CheckFinding>,
}

pub struct CheckFinding {
    pub id: Uuid,
    pub fingerprint: String,
    pub affected_objects: Vec<RevisionedRef>,
    pub rule_basis: String,
    pub severity: String,
    pub explanation: String,
    pub suggested_next_action: Option<String>,
}
```

Finding fingerprints must be deterministic for identical variant, rule/checker
versions, normalized target identity, and normalized observed values. The
enclosing `CheckRun` supplies revision scope; adding a waiver or accepted
disposition must not invalidate the fingerprint it targets. Waivers, proposals,
and repairs target stable finding fingerprints and affected `ObjectId`s, not
`(domain, index)`.

Current implementation: fingerprint-scoped schematic waivers are authored by
`Operation::CreateSchematicWaiver` and removed by
`Operation::DeleteSchematicWaiver`; fingerprint-scoped accepted deviations are
authored by `Operation::CreateSchematicDeviation` and removed by
`Operation::DeleteSchematicDeviation`. The CLI surfaces
`project waive-finding <root> --fingerprint <sha256:...> --rationale <text>`
and
`project accept-deviation <root> --fingerprint <sha256:...> --rationale <text>`
commit through `OperationBatch` and the append-only journal, so the same edits
participate in revision guards, source-shard staging, undo, redo, and
resolver-materialized readback.

### 0.11 Implementation Slices

Foundational slices, in dependency order:

1. Add `ObjectId`, `ObjectRevision`, `ModelRevision`, `ComponentInstance`,
   `NetId`, `NetAnchor`, and Import Map `import_key`.
2. Add `ProjectResolver` over source shards and preserve old project readers as
   compatibility loaders feeding the resolver.
3. Introduce typed `Operation` / `OperationBatch`, `Proposal`, and the single
   fsync-journaled `commit()` path.
4. Migrate current imported-board transactions and native JSON writers behind
   `commit()`; forbid private source-shard writes.
5. Add relationship records, derived relationship status, sparse variants, and
   revision-keyed invalidation.
6. Add honest `ZoneFill` derived state before treating zone copper as
   fabrication-valid.
7. Add `OutputJob`, `OutputJobRun`, artifact metadata, `CheckRun`, and `CheckFinding`
   revision/fingerprint addressing.

Current proposal/apply implementation:

- `ProposalApplyValidation` is the shared engine validation object for generic
  proposal apply policy.
- `apply_accepted_proposal()` rejects with stable blocker codes for missing
  acceptance, stale model revision, and missing prepared-revision guards before
  invoking `commit_journaled()`.
- `review_proposal_status()` refuses to mark a stale or unguarded draft as
  `accepted`; stale drafts may still be deferred or rejected.

## 1. Core Types

Status: **Current implementation / Compatibility**, except where a type is
referenced by Section 0 as target substrate. The type catalog below documents
the current IR shape used by engine code and import/export paths. It should be
migrated behind `DesignModel` / `ProjectResolver`, not treated as a competing
authority model.

All coordinates are `i64` nanometers. All angles are `i32` tenths of degree.
All identifiers are `Uuid`. See docs/CANONICAL_IR.md for rationale.

### 1.1 Geometry Primitives

```rust
pub struct Point { pub x: i64, pub y: i64 }
pub struct Rect { pub min: Point, pub max: Point }

pub struct Polygon {
    pub vertices: Vec<Point>,
    pub closed: bool,          // last→first implicit edge
}

pub struct Arc {
    pub center: Point,
    pub radius: i64,
    pub start_angle: i32,      // tenths of degree
    pub end_angle: i32,
}

pub type LayerId = i32;        // well-known: 1=Top, N=Bottom, 2..N-1=Inner
```

### 1.1a Shared Enums and Reference Types

```rust
pub enum PinDirection {
    Input,
    Output,
    Bidirectional,
    Passive,
    PowerIn,
    PowerOut,
    OpenCollector,
    OpenEmitter,
    TriState,
    NoConnect,
}

pub struct AlternateName {
    pub name: String,
    pub kind: String,
}

pub enum Lifecycle {
    Active,
    Nrnd,
    Eol,
    Obsolete,
    Unknown,
}

pub enum StackupLayerType {
    Copper,
    Dielectric,
    SolderMask,
    Silkscreen,
    Paste,
    Mechanical,
}

pub enum PortDirection {
    Input,
    Output,
    Bidirectional,
    Passive,
}

pub struct Point3D {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

pub struct Euler3D {
    pub roll_tenths_deg: i32,
    pub pitch_tenths_deg: i32,
    pub yaw_tenths_deg: i32,
}

pub struct Transform3D {
    pub translation_nm: Point3D,
    pub rotation_tenths_deg: Euler3D,
    pub scale: f32,                       // 1.0 default
}

pub enum ModelFormat {
    Step,                                 // .step / .stp
    Wrl,                                  // VRML — KiCad legacy
    Iges,                                 // .igs / .iges — legacy
    Obj,                                  // Wavefront — hobbyist
    Gltf,                                 // glTF 2.0 — web / M7 GUI
}

/// Provenance of any attached external file (3D model OR behavioural model).
/// Single canonical shape so 3D-geometry and behavioural-model attachments
/// share one provenance contract.
pub struct ModelProvenance {
    pub source: String,                   // URL or local path of origin
    pub vendor: Option<String>,           // canonical vendor (JEP106-normalised)
    pub fetched_at: Option<DateTime<Utc>>,
    pub sha256: String,                   // identity-stable hash
}

pub struct ModelRef {
    pub path: String,
    pub format: ModelFormat,
    pub transform: Transform3D,
    pub provenance: Option<ModelProvenance>,
}

/// Behavioural-model attachment: IBIS / SPICE / Touchstone / IBIS-AMI /
/// Verilog-A / VHDL-AMS / Compact Thermal. Distinct from `ModelRef`,
/// which is for 3D geometry only.
pub enum ModelRole {
    Spice,                                // SPICE netlist (.cir / .lib / .sub / .inc)
    Ibis,                                 // IBIS .ibs file
    IbisIss,                              // IBIS-ISS subcircuit
    IbisAmi,                              // IBIS-AMI bundle (.ami + binaries)
    Touchstone,                           // S-parameter file (.s1p .. .sNp)
    VerilogA,                             // Verilog-A source
    VerilogAms,                           // Verilog-AMS source
    VhdlAms,                              // VHDL-AMS source
    CompactThermal,                       // CTM / ECXML / JESD15-4
}

pub enum SpiceDialect {
    Berkeley3,
    Ngspice,
    LTspice,
    PSpice,
    HSpice,
    Xyce,
    Spectre,
    Unknown,
}

pub enum EncryptionScheme {
    IbisBird176,                          // IBIS BIRD-176 (AES-128, vendor key)
    PSpiceEncryptIt,
    HSpiceAvantHash,
    LTspiceObfuscation,
    SpectreEncrypt,
    Other(String),
}

pub enum ModelFormatMetadata {
    Spice { ngspice_validates: Option<bool> },
    Ibis { ibis_version: String, has_ami: bool },
    IbisAmi { ami_version: String, platform_binaries: HashMap<String, String> },
    Touchstone { ports: u32, frequency_range_hz: (f64, f64) },
    None,
}

pub struct ModelAttachment {
    pub uuid: Uuid,                       // pool-resolved UUID
    pub model_uuid: Uuid,                 // → pool model entity (pool/models/<role>/<sha256>)
    pub role: ModelRole,
    pub dialect: Option<SpiceDialect>,    // for SPICE only
    pub model_names: Vec<String>,         // [Model] names (IBIS), .MODEL/.SUBCKT names (SPICE)
    pub encrypted: bool,
    pub encryption_scheme: Option<EncryptionScheme>,
    pub provenance: Option<ModelProvenance>,
    pub format_metadata: ModelFormatMetadata,
}

pub enum Primitive {
    Line { from: Point, to: Point, width: i64 },
    Rect { min: Point, max: Point, width: i64 },
    Circle { center: Point, radius: i64, width: i64 },
    Polygon { polygon: Polygon, width: i64 },
    Arc { arc: Arc, width: i64 },
    Text { text: String, position: Point, rotation: i32 },
}
```

### 1.2 Pool Types

```rust
pub struct Pin {
    pub uuid: Uuid,
    pub name: String,
    pub direction: PinDirection,  // Input, Output, Bidirectional, Passive, Power, OpenCollector, NC
    pub swap_group: u32,          // 0 = not swappable
    pub alternates: Vec<AlternateName>,
}

pub struct Unit {
    pub uuid: Uuid,
    pub name: String,
    pub manufacturer: String,
    pub pins: HashMap<Uuid, Pin>,
    pub tags: HashSet<String>,
}

pub struct Gate {
    pub uuid: Uuid,
    pub name: String,
    pub unit: Uuid,       // → Unit
    pub symbol: Uuid,     // → Symbol
}

pub struct Entity {
    pub uuid: Uuid,
    pub name: String,
    pub prefix: String,   // R, C, U, etc.
    pub manufacturer: String,
    pub gates: HashMap<Uuid, Gate>,
    pub tags: HashSet<String>,
}

pub struct Pad {
    pub uuid: Uuid,
    pub name: String,
    pub position: Point,
    pub padstack: Uuid,   // → Padstack
    pub layer: LayerId,
}

pub struct Package {
    pub uuid: Uuid,
    pub name: String,
    pub pads: HashMap<Uuid, Pad>,
    pub courtyard: Polygon,
    pub silkscreen: Vec<Primitive>,
    pub models_3d: Vec<ModelRef>,
    pub body_height_nm: Option<i64>,           // tallest authored body height — required for IDF 3.0 export
    pub body_height_mounted_nm: Option<i64>,   // tall-component / standoff-aware mounted height
    pub tags: HashSet<String>,
}

pub struct PadMapEntry {
    pub gate: Uuid,       // → Gate
    pub pin: Uuid,        // → Pin
}

pub struct Part {
    pub uuid: Uuid,
    pub entity: Uuid,                                // → Entity
    pub package: Uuid,                               // → Package
    pub pad_map: HashMap<Uuid, PadMapEntry>,         // Pad UUID → (Gate, Pin)
    pub mpn: String,
    pub manufacturer: String,
    pub manufacturer_jep106: Option<u16>,            // JEDEC JEP106 manufacturer ID (canonicalised vendor identity)
    pub value: String,
    pub description: String,
    pub datasheet: String,
    pub parametric: HashMap<String, String>,
    pub orderable_mpns: Vec<String>,
    pub packaging_options: Vec<PackagingOption>,     // EIA-481 reel / tape / tray / tube / cut variants
    pub tags: HashSet<String>,
    pub lifecycle: Lifecycle,                        // Active, NRND, EOL, Obsolete, Unknown
    pub base: Option<Uuid>,                          // → Part (inheritance)
    pub behavioural_models: Vec<ModelAttachment>,    // IBIS / SPICE / Touchstone / IBIS-AMI / Compact-Thermal
    pub thermal: Option<ThermalSpec>,                // JESD15-3 two-resistor + max junction
    pub supply_chain_offers: Option<Vec<SupplyOffer>>,    // Octopart / distributor cache (derived)
    pub last_supply_chain_check: Option<DateTime<Utc>>,   // when the cache was last refreshed
}

/// Two-resistor thermal model per JEDEC JESD15-3 plus DELPHI/JESD15-4
/// boundary parameters. Compact-thermal multi-node models attach via
/// `Part.behavioural_models` with `ModelRole::CompactThermal`.
pub struct ThermalSpec {
    pub theta_ja_c_per_w: Option<f32>,
    pub theta_jc_top_c_per_w: Option<f32>,
    pub theta_jc_bot_c_per_w: Option<f32>,
    pub theta_jb_c_per_w: Option<f32>,
    pub max_junction_c: Option<f32>,
    pub thermal_reference: Option<String>,           // "JESD51-2 still-air, 1S board"
}

/// EIA-481 packaging options keyed off the canonical part MPN.
pub enum PackagingKind {
    Reel { tape_width_mm: u16, reel_diameter_inch: u8, qty_per_reel: u32 },
    Tray { qty_per_tray: u32 },
    Tube { qty_per_tube: u32 },
    Bag { qty_per_bag: u32 },
    Cut { qty: u32 },                                // cut tape strip
}

pub struct PackagingOption {
    pub kind: PackagingKind,
    pub mpn_suffix: Option<String>,                  // e.g. TI's 'R' or 'T' suffix
}

/// Distributor offer cache. Derived data — refreshed on demand via the
/// `refresh_supply_chain` MCP tool. Not authored.
pub struct SupplyOffer {
    pub distributor: String,
    pub price_breaks: Vec<(u32, f64, String)>,       // (qty, price, currency)
    pub stock: Option<u32>,
    pub lead_time_weeks: Option<u32>,
    pub link: String,
}
```

### 1.3 Board Types

Status: **Current implementation / Compatibility**. `Board` currently groups
physical implementation state for imports, queries, DRC, and export. Target
implementation keeps board data as physical source shards resolved into
`DesignModel`; cross-domain joins must use `ComponentInstance`, `NetId`, and
`Relationship`, not reference strings or board-local assumptions.

```rust
pub struct Board {
    pub uuid: Uuid,
    pub name: String,
    pub stackup: Stackup,
    pub outline: Polygon,
    pub packages: HashMap<Uuid, PlacedPackage>,
    pub tracks: HashMap<Uuid, Track>,
    pub vias: HashMap<Uuid, Via>,
    pub zones: HashMap<Uuid, Zone>,
    pub nets: HashMap<Uuid, Net>,
    pub net_classes: HashMap<Uuid, NetClass>,
    pub rules: RuleSet,
    pub keepouts: Vec<Keepout>,
    pub dimensions: Vec<Dimension>,
    pub texts: Vec<BoardText>,
}

pub type RuleSet = Vec<Rule>;

pub struct PlacedPackage {
    pub uuid: Uuid,
    pub part: Uuid,           // → Part
    pub reference: String,    // R1, U1, etc.
    pub value: String,
    pub position: Point,
    pub rotation: i32,        // tenths of degree
    pub layer: LayerId,       // top or bottom
    pub locked: bool,
}

pub struct Track {
    pub uuid: Uuid,
    pub net: Uuid,
    pub from: Point,
    pub to: Point,
    pub width: i64,
    pub layer: LayerId,
}

pub struct Via {
    pub uuid: Uuid,
    pub net: Uuid,
    pub position: Point,
    pub drill: i64,
    pub diameter: i64,
    pub from_layer: LayerId,
    pub to_layer: LayerId,
}

pub struct Zone {
    pub uuid: Uuid,
    pub net: Uuid,
    pub polygon: Polygon,     // authored boundary
    pub layer: LayerId,
    pub priority: u32,
    pub thermal_relief: bool,
    pub thermal_gap: i64,
    pub thermal_spoke_width: i64,
    // fill geometry is DERIVED, not stored here
}

pub struct Net {
    pub uuid: Uuid,
    pub name: String,
    pub class: Uuid,                          // → NetClass
    pub controlled_impedance: Option<ImpedanceSpec>,  // per-net impedance target — IPC-2581 Rev C / ODB++ aware
}

/// Per-net controlled-impedance specification. Consumed by the deferred
/// M5+ `Impedance` rule type and by IPC-2581 Rev C `<ImpedancesProperties>`
/// / ODB++ impedance-control attribute export.
pub struct ImpedanceSpec {
    pub target_ohms: serde_json::Number,      // 50 (single-ended), 90 (USB), 100 (LVDS), etc.
    pub tolerance_pct: serde_json::Number,    // ±10 typical
    pub controlled_dielectric: Option<LayerId>,  // → StackupLayer id the impedance is controlled against
}

pub struct NetClass {
    pub uuid: Uuid,
    pub name: String,
    pub clearance: i64,
    pub track_width: i64,
    pub via_drill: i64,
    pub via_diameter: i64,
    pub diffpair_width: i64,
    pub diffpair_gap: i64,
}

pub struct Stackup {
    pub layers: Vec<StackupLayer>,
}

pub struct StackupLayer {
    pub id: LayerId,
    pub name: String,
    pub layer_type: StackupLayerType,         // Copper, Dielectric, SolderMask, Silkscreen, Paste, Mechanical
    pub thickness_nm: i64,
    // Material properties: required by ODB++, IPC-2581 Rev C, and any
    // controlled-impedance work. All `Option<>`-wrapped so existing
    // imports (KiCad ≤7) deserialize without populating them; KiCad 8+
    // populates from the `stackup-material` block in `.kicad_pro`.
    pub dielectric_constant: Option<f32>,     // Dk, dimensionless
    pub loss_tangent: Option<f32>,            // Df, dimensionless
    pub copper_weight_oz: Option<f32>,        // 0.5, 1.0, 2.0 typical
    pub roughness_um: Option<f32>,            // Rrms surface roughness (microns)
    pub material_name: Option<String>,        // FR-4, Rogers 4350B, etc.
}

pub struct Keepout {
    pub uuid: Uuid,
    pub polygon: Polygon,
    pub layers: Vec<LayerId>,
    pub kind: String,          // copper, via, component, mixed
}

pub struct Dimension {
    pub uuid: Uuid,
    pub from: Point,
    pub to: Point,
    pub text: Option<String>,
}

pub struct BoardText {
    pub uuid: Uuid,
    pub text: String,
    pub position: Point,
    pub rotation: i32,
    pub layer: LayerId,
}
```

### 1.4 Schematic Types

Status: **Current implementation / Compatibility**. `Schematic` currently
groups electrical authoring/query state. Target implementation keeps schematic
sheets as electrical source shards resolved into `DesignModel`; variant
handling migrates from dense fitted-component maps to sparse
`VariantOverlay`, and schematic/PCB joins migrate to `ComponentInstance` and
`Relationship`.

```rust
pub struct Schematic {
    pub uuid: Uuid,
    pub sheets: HashMap<Uuid, Sheet>,
    pub sheet_definitions: HashMap<Uuid, SheetDefinition>,
    pub sheet_instances: HashMap<Uuid, SheetInstance>,
    pub variants: HashMap<Uuid, Variant>,
    pub waivers: Vec<CheckWaiver>,
}

pub struct Sheet {
    pub uuid: Uuid,
    pub name: String,
    pub frame: Option<SheetFrame>,
    pub symbols: HashMap<Uuid, PlacedSymbol>,
    pub wires: HashMap<Uuid, SchematicWire>,
    pub junctions: HashMap<Uuid, Junction>,
    pub labels: HashMap<Uuid, NetLabel>,
    pub buses: HashMap<Uuid, Bus>,
    pub bus_entries: HashMap<Uuid, BusEntry>,
    pub net_declarations: HashMap<Uuid, NetDeclaration>, // absent in old sheets: empty
    pub ports: HashMap<Uuid, HierarchicalPort>,
    pub noconnects: HashMap<Uuid, NoConnectMarker>,
    pub texts: HashMap<Uuid, SchematicText>,
    pub drawings: HashMap<Uuid, SchematicPrimitive>,
}

pub struct SheetFrame {
    pub uuid: Uuid,
    pub title: String,
    pub revision: Option<String>,
    pub company: Option<String>,
    pub page_number: Option<String>,
}

pub struct SheetInstance {
    pub uuid: Uuid,
    pub definition: Uuid,   // → SheetDefinition
    pub parent_sheet: Option<Uuid>,
    pub position: Point,
    pub name: String,
}

pub struct SheetDefinition {
    pub uuid: Uuid,
    pub root_sheet: Uuid,   // → Sheet
    pub name: String,
}

pub struct PlacedSymbol {
    pub uuid: Uuid,
    pub part: Option<Uuid>,       // → Part, if assigned
    pub entity: Option<Uuid>,     // → Entity, if imported without full Part
    pub gate: Option<Uuid>,       // → Gate for multi-gate entities
    pub reference: String,
    pub value: String,
    pub fields: Vec<SymbolField>,
    pub position: Point,
    pub rotation: i32,
    pub mirrored: bool,
    pub unit_selection: Option<String>,
    pub display_mode: SymbolDisplayMode,
    pub pin_overrides: Vec<PinDisplayOverride>,
    pub hidden_power_behavior: HiddenPowerBehavior,
}

pub struct SymbolField {
    pub uuid: Uuid,
    pub key: String,
    pub value: String,
    pub position: Option<Point>,
    pub visible: bool,
}

pub enum SymbolDisplayMode {
    LibraryDefault,
    ShowHiddenPins,
    HideOptionalPins,
}

pub struct PinDisplayOverride {
    pub pin: Uuid,              // → Pin
    pub visible: bool,
    pub position: Option<Point>,
}

pub enum HiddenPowerBehavior {
    SourceDefinedImplicit,
    ExplicitPowerObject,
    PreservedAsImportedMetadata,
}

pub struct SchematicWire {
    pub uuid: Uuid,
    pub from: Point,
    pub to: Point,
}

pub struct Junction {
    pub uuid: Uuid,
    pub position: Point,
}

pub enum LabelKind {
    Local,
    Global,
    Hierarchical,
    Power,
}

pub struct NetLabel {
    pub uuid: Uuid,
    pub kind: LabelKind,
    pub name: String,
    pub position: Point,
}

pub struct Bus {
    pub uuid: Uuid,
    pub name: String,
    pub members: Vec<String>,
}

pub struct NetDeclaration {
    pub uuid: Uuid,
    pub name: String,
}

pub struct BusEntry {
    pub uuid: Uuid,
    pub bus: Uuid,              // → Bus
    pub wire: Option<Uuid>,     // → SchematicWire
    pub member_declaration: Option<ElectricalOccurrence>, // explicit qualified source
    pub position: Point,
}

pub struct HierarchicalPort {
    pub uuid: Uuid,
    pub name: String,
    pub direction: PortDirection,
    pub position: Point,
}

pub struct NoConnectMarker {
    pub uuid: Uuid,
    pub symbol: Uuid,           // → PlacedSymbol
    pub pin: Uuid,              // → Pin
    pub position: Point,
}

pub struct SchematicText {
    pub uuid: Uuid,
    pub text: String,
    pub position: Point,
    pub rotation: i32,
}

pub enum SchematicPrimitive {
    Line { uuid: Uuid, from: Point, to: Point },
    Rect { uuid: Uuid, min: Point, max: Point },
    Circle { uuid: Uuid, center: Point, radius: i64 },
    Arc { uuid: Uuid, arc: Arc },
}

pub struct Variant {
    pub uuid: Uuid,
    pub name: String,
    pub fitted_components: HashMap<Uuid, bool>,  // logical component UUID → fitted state
}

pub struct BoardNetInfo {
    pub uuid: Uuid,
    pub name: String,
    pub class: String,
    pub pins: Vec<NetPinRef>,
    pub tracks: usize,
    pub vias: usize,
    pub routed_length_nm: i64,
    pub routed_pct: f32,
}

pub struct SchematicNetInfo {
    pub uuid: Uuid,
    pub name: String,
    pub class: Option<String>,
    pub pins: Vec<NetPinRef>,
    pub labels: usize,
    pub ports: usize,
    pub sheets: Vec<String>,
    pub semantic_class: Option<String>,
}

pub struct NetPinRef {
    pub component: String,
    pub pin: String,
}

pub struct SheetSummary {
    pub uuid: Uuid,
    pub name: String,
    pub symbols: usize,
    pub ports: usize,
    pub labels: usize,
    pub buses: usize,
}

pub struct SymbolInfo {
    pub uuid: Uuid,
    pub sheet: Uuid,
    pub reference: String,
    pub value: String,
    pub position: Point,
    pub rotation: i32,
    pub mirrored: bool,
    pub part_uuid: Option<Uuid>,
    pub entity_uuid: Option<Uuid>,
    pub gate_uuid: Option<Uuid>,
}

pub struct PortInfo {
    pub uuid: Uuid,
    pub sheet: Uuid,
    pub name: String,
    pub direction: PortDirection,
    pub position: Point,
}

pub struct LabelInfo {
    pub uuid: Uuid,
    pub sheet: Uuid,
    pub kind: LabelKind,
    pub name: String,
    pub position: Point,
}

pub struct BusInfo {
    pub uuid: Uuid,
    pub sheet: Uuid,
    pub name: String,
    pub members: Vec<String>,
}

pub struct BusEntryInfo {
    pub uuid: Uuid,
    pub sheet: Uuid,
    pub bus: Uuid,
    pub wire: Option<Uuid>,
    pub position: Point,
}

pub struct NoConnectInfo {
    pub uuid: Uuid,
    pub sheet: Uuid,
    pub symbol: Uuid,
    pub pin: Uuid,
    pub position: Point,
}

pub struct SymbolFieldInfo {
    pub uuid: Uuid,
    pub symbol: Uuid,
    pub key: String,
    pub value: String,
    pub visible: bool,
    pub position: Option<Point>,
}

pub struct HierarchyInfo {
    pub instances: Vec<SheetInstanceInfo>,
    pub links: Vec<HierarchicalLinkInfo>,
}

pub struct SheetInstanceInfo {
    pub uuid: Uuid,
    pub definition: Uuid,
    pub parent_sheet: Option<Uuid>,
    pub position: Point,
    pub name: String,
}

pub struct HierarchicalLinkInfo {
    pub parent_sheet: Uuid,
    pub child_sheet: Uuid,
    pub parent_port: Uuid,
    pub child_port: Uuid,
    pub net: Uuid,
}

pub struct ConnectivityDiagnosticInfo {
    pub kind: String,
    pub severity: String,
    pub message: String,
    pub objects: Vec<Uuid>,
}
```

### 1.5 Rule Types

```rust
pub struct Rule {
    pub uuid: Uuid,
    pub name: String,
    pub scope: RuleScope,      // expression tree (see CANONICAL_IR.md §6)
    pub priority: u32,         // higher wins
    pub enabled: bool,
    pub rule_type: RuleType,
    pub parameters: RuleParams,
}

pub enum RuleType {
    ClearanceCopper,
    TrackWidth,
    ViaHole,
    ViaAnnularRing,
    HoleSize,
    SilkClearance,
    ProcessAperture,
    Connectivity,
    // M5+: Impedance, LengthMatch, DiffpairGap, DiffpairSkew
}

pub enum RuleParams {
    Clearance { min: i64 },
    TrackWidth { min: i64, preferred: i64, max: i64 },
    ViaHole { min: i64, max: i64 },
    ViaAnnularRing { min: i64 },
    HoleSize { min: i64, max: i64 },
    SilkClearance { min: i64 },
    ProcessAperture { min_mask_expansion: i64, min_paste_reduction: i64 },
    Connectivity {},  // hard pass/fail, no parameters
}
```

### 1.6 RuleScope Support Matrix

| Node | M2 | M6+ | Notes |
|------|-----|------|-------|
| `All` | eval | eval | Matches everything |
| `Net(uuid)` | eval | eval | Matches specific net |
| `NetClass(uuid)` | eval | eval | Matches all nets in class |
| `Layer(id)` | eval | eval | Matches objects on layer |
| `And(a, b)` | parse, error | eval | "rule uses And, not supported until M6" |
| `Or(a, b)` | parse, error | eval | |
| `Not(a)` | parse, error | eval | |
| `InComponent(uuid)` | parse, error | eval | |
| `HasPackage(glob)` | parse, error | eval | |
| `NetNameRegex(re)` | parse, error | eval | |
| `IsDiffpair` | parse, error | eval | |
| `IsVia` | parse, error | eval | |
| `IsPad` | parse, error | eval | |
| `IsSMD` | parse, error | eval | |
| `InArea(uuid)` | parse, error | eval | |

"parse, error" means: the expression deserializes correctly and is
preserved in the data model, but the M2 evaluator returns
`Err(UnsupportedScope { node: "And", available_from: "M6" })`.

---

## 2. Object Invariants

These must hold at all times in a valid design state.

### Identity
- Every authored object has a non-nil UUID.
- No two authored objects of the same type share a UUID.
- References (Uuid fields pointing to other objects) are non-dangling.
  A dangling reference is a hard validation error.

### Geometry
- All coordinates are nanometers (i64). No floating point in authored geometry.
- Board outline is a closed polygon with counter-clockwise winding.
- Track endpoints lie within the board outline (or are explicitly flagged).
- Via position lies within the board outline.

### Connectivity
- Every Track.net and Via.net references a valid Net.
- Every PlacedPackage.part references a valid Part in the pool.
- The connectivity graph is recomputed from authored data. It is never
  manually edited.
- Schematic connectivity is recomputed from authored schematic data. It is
  never manually edited or imported as canonical truth.

### Schematic Semantics
- Every placed symbol pin attachment resolves either to exactly one net or to
  an explicit unconnected/no-connect state.
- Hierarchical labels and ports must resolve deterministically.
- Buses are containers for scalar nets, not electrical nets themselves.
- No-connect markers target an exact symbol-pin pair.
- Multi-gate identity and field edits must survive annotation and ECO.
- Hidden power behavior must remain explicit in authored data or preserved as
  imported metadata until promoted.
- Sheet instances are authoritative hierarchy objects; hierarchy resolution
  never depends on page order alone.
- Variants are project-level authored data over logical components.
- Variant selection is schematic-authoritative; board fitted state is derived
  from component identity rather than separately authored per-package state.

### Rules
- Every Rule.scope is a valid RuleScope expression.
- Rules with higher priority override rules with lower priority.
- At most one rule of each RuleType matches any given object or object pair.

### Checking
- ERC findings are derived from schematic connectivity and pin semantics.
- DRC findings are derived from board geometry, board connectivity, and rules.
- Waivers are authored data and must target a specific checking domain.

---

## 3. Operations

Status: **Current implementation / Compatibility**. The trait and `Transaction`
shape below describe the existing operation model. Target implementation is the
Section 0 `Operation` / `OperationBatch` / `Proposal` / single `commit()` model
with durable fsync journal and revision production.

### Operation Trait
See docs/CANONICAL_IR.md §4 for the canonical definition.

```rust
pub trait Operation: Send + Sync {
    fn validate(&self, design: &Design) -> Result<(), OpError>;
    fn execute(&self, design: &mut Design) -> Result<OpDiff, OpError>;
    fn inverse(&self, diff: &OpDiff) -> Option<Box<dyn Operation>>;
    fn describe(&self) -> String;
    fn serialize(&self) -> serde_json::Value;
}
```

### OpDiff
```rust
pub struct OpDiff {
    pub created: Vec<(ObjectType, Uuid)>,
    pub modified: Vec<(ObjectType, Uuid, serde_json::Value)>,  // previous state
    pub deleted: Vec<(ObjectType, Uuid, serde_json::Value)>,   // deleted object
}
```

### Transaction
```rust
pub struct Transaction {
    pub id: Uuid,
    pub operations: Vec<(Box<dyn Operation>, OpDiff)>,
    pub description: String,
}
```

### Library Model Attachment Operations

Attaching or detaching a behavioural model on a `Part` is an authored
operation: it must flow through the transaction model so the audit
trail and undo/redo stack remain correct.

```rust
/// Attach a behavioural-model file (IBIS / SPICE / Touchstone /
/// IBIS-AMI / Verilog-A / VHDL-AMS / Compact Thermal) to a Part.
/// Reads the file at attach time to populate `ModelAttachment`
/// metadata (model names, encryption status, format metadata).
pub struct AttachModel {
    pub part_uuid: Uuid,
    pub model_path: PathBuf,                  // file to attach
    pub role: ModelRole,
}

/// Detach a previously-attached model from a Part. Reversible —
/// the OpDiff carries the full `ModelAttachment` so `inverse()`
/// can recreate it.
pub struct DetachModel {
    pub part_uuid: Uuid,
    pub model_attachment_uuid: Uuid,
}
```

Both operations are **fully reversible**:

- `AttachModel.inverse()` returns a `DetachModel` for the same
  attachment UUID.
- `DetachModel.inverse()` returns an `AttachModel` re-creating the
  original attachment from the OpDiff payload (including the source
  path snapshot).

Current native implementation note: the substrate journal records this field
mutation as typed `AttachPoolPartModel` / `DetachPoolPartModel` operations over
the target `Part.behavioural_models` array. Each operation carries the previous
and next attachment arrays, so replay, undo, and redo restore exact attachment
ordering without storing vendor model bytes in the journal.

The pool-side model file lives in
`pool/models/<role>/<sha256>.<ext>`; attach/detach manipulates the
`Part.behavioural_models` reference list, never the pool file itself.

### Undo semantics
- Undo reverts the most recent transaction (all operations in reverse order).
- Redo replays the most recently undone transaction.
- A new operation after undo clears the redo stack.
- Undo/redo operates on transactions, not individual operations.

### Derived data invalidation
After a transaction commits:
1. Identify which nets are affected (from OpDiff created/modified/deleted).
2. Recompute connectivity for affected nets only.
3. Recompute schematic connectivity for affected sheets/nets only.
4. Recompute airwires for nets with board connectivity changes.
5. Re-run ERC for schematic-domain changes affecting electrical intent.
6. Re-run DRC for board-domain changes affecting physical checks.
7. Invalidate zone fills intersecting modified geometry (lazy recompute).

---

## 4. Serialization Contract

### JSON format
- Maps: keys sorted alphabetically.
- Integers: no leading zeros, no trailing `.0`.
- UUIDs: lowercase hyphenated form (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`).
- Coordinates: integer nanometers, never floating point.
- Arrays: ordered as semantically meaningful (vertices in polygon order,
  layers in stackup order) or by UUID (for unordered collections).
- Schema version: `"schema_version": 1` at document root.
- Encoding: UTF-8, no BOM.

### Determinism guarantee
Same authored data → byte-identical JSON output on every run, every platform.
This is a hard requirement verified by golden tests.

---

## 5. Engine API

### API Contract Mode

This section tracks contract layers:
- **Target product-mechanics substrate (authoritative for new work)**:
  Section 0 `DesignModel`, `ProjectResolver`, source shards, stable identity,
  `OperationBatch`, `Proposal`, single `commit()`, journal/recovery,
  `CheckRun`, `ArtifactMetadata`, `OutputJob`, and `OutputJobRun`.
- **Current implementation contract (authoritative for code today)**:
  methods implemented in `crates/engine/src/api/mod.rs`.
- **Compatibility contract**: old Board/Schematic/KiCad/import APIs retained
  while migrated behind the target substrate.
- **Legacy Target M2+ contract**: fuller pre-product-mechanics method surface
  required by earlier milestone exit gates. It is superseded for new design by
  Section 0 but remains useful for compatibility planning.

Unless explicitly marked as `Target M2+`, method signatures in this section
refer to the current implementation contract.

### 5.1 Current Implemented Engine API

The native import family also exposes
`api::native_write::imports::build_kicad_board_import_with_fills` under PM056.
It builds one guarded source/generated-evidence batch, preserving Zone identity,
complete saved copper, final native basis, stale refusal and canonical history.
The compatibility-only board import builder retains its existing interface;
GUI/CLI callers cannot privately manufacture current copper or trigger refill
from selection. This is the bounded S5A-C03 imported-fill repair, not general
import qualification or a manufacturing allowance.

The total `pub fn` surface across `crates/engine/src/api/` (excluding
tests) is **locked via** `specs/SPEC_PARITY.md` → `engine_api_pub_fns`.
At the GP-CM03 Project-genesis refresh the inventory contains 203 methods. Any
add/rename/remove must refresh that inventory in the same change
(`python3 scripts/check_spec_parity.py --update`).

Methods are grouped below by defining file. The Engine struct itself is
defined in `crates/engine/src/api/mod.rs`.

#### `api/mod.rs` — Engine lifecycle and undo/redo flags

| Method | Notes |
|--------|-------|
| `new` | Construct an `Engine` with an in-memory pool |
| `has_open_project` | True once a design has been imported or natively opened |
| `can_undo` | True if the undo stack is non-empty |
| `can_redo` | True if the redo stack is non-empty |

#### `api/project_surface.rs` — Project lifecycle, pool access, explanations

Status: **Current implementation / Compatibility**. `import` and library import
APIs remain supported inputs, but target imported identity is the Import Map
`import_key` flow in Section 0.7. `explain_violation` is compatibility; target
explanations live on `CheckFinding`.

| Method | Notes |
|--------|-------|
| `import` | Import a KiCad or Eagle design |
| `close_project` | Drop the open design and reset undo/redo stacks |
| `import_eagle_library` | Import an Eagle `.lbr` library into the pool |
| `import_kicad_footprint` | Import a KiCad footprint into the pool |
| `search_pool` | Search pool by keyword/criteria |
| `get_part` | Resolve part detail by UUID |
| `get_package` | Resolve package detail by UUID |
| `explain_violation` | Produce a `ViolationExplanation` for an ERC/DRC finding |

#### `api/project_surface/project_surface_replacements.rs` — Replacement planning surfaces

| Method | Notes |
|--------|-------|
| `get_package_change_candidates` | Component-scoped package compatibility report |
| `get_part_change_candidates` | Component-scoped part compatibility report |
| `get_component_replacement_plan` | Unified replacement planning report |
| `get_scoped_component_replacement_plan` | Scoped preview using policy + filter |
| `edit_scoped_component_replacement_plan` | Apply exclusions / overrides to a preview |

#### `api/library_store.rs` — Native library workspace service

| Method | Notes |
|--------|-------|
| `library_store_request` | Tool-origin adapter for native library SQLite schema 1/2 reads; direct automated workspace writes refuse |
| `library_store_request_with_source` | Trusted transport supplies actual `CommitSource`; store UUID, resource policy, exact revisions and guarded transactions remain engine-owned; direct Tool/Assistant workspace writes refuse until reviewed workspace-proposal support exists |

The CLI exposes these requests through `pool store PATH --request FILE`.
With `--project`, the engine's `native_write::library_store::prepare_acquisition`
or existing library-change builder prepares the existing project proposal;
`--preview` creates no proposal. Acquisition retains candidates, while separate
guarded adoption changes active project revisions. The read-only
`inspect_geometry_selection` request requires `--preview` and returns the existing
physical correspondence and planned updates for review. Its returned intent is
checked again by ordinary adoption; inspection supplies no commit certificate.
Explicit `--apply` uses the existing manual CLI native commit path and refuses
Tool/Assistant origin. It never silently falls back from a failed proposal.
The existing physical proposal wrapper currently refuses its appended metadata
operation (`dat-physical-library-proposal-metadata-aarb`); manual physical adoption
uses the explicit native route with the same geometry and journal guards.
This is the bounded core
proving implementation under SL-065, with existing manifest V1/V2 and project
history semantics; full-library migration and conditional extensions remain
outside its readiness claim. The actual source-bound
[ordinary CLI proof](../docs/reviews/library-sql-core-proof.json) records the
delivered slice under `dat-library-sql-core-proof-5d13`, including retained
refusals, exact engineering/lock restoration and qualified history anchors.

The current `b3av` source uses library schema 2 for exact selected-closure and
bounded affected-user reads; metadata/history queries are paged and generation-qualified.
New stores default to schema 2; existing schema 1 stores require explicit upgrade,
preserving store UUID, immutable bytes and retained library history. Portable V1
and existing native project manifest V1/V2, locks and journal remain unchanged.
Actual full-catalog migration and supported native workflow evidence are recorded
separately under SQL-M02/SQL-M03 and in the
[consolidated delivery review](../docs/reviews/library-sql-core-migration.json).
The earlier proving receipt retains its original bounded scope.

`native_write::library_assets::initialize_library_service_from_environment`
selects a trusted finite local resource policy without startup census or conversion.
`install_library_host_policy` is a trusted local-process bootstrap helper, not a
wire operation: it publishes a fresh positive finite profile at the installed
preference provider's `configuration_base/datum/library-resource-policy.json`.
The explicit `DATUM_LIBRARY_RESOURCE_POLICY_FILE` override takes precedence,
including errors. Installation refuses an existing profile or selected override;
it never silently overwrites or raises either. Requests, projects and publishers
cannot supply host limits.

For an explicitly selected source set, `datum-eda pool migration-preflight`
measures current source groups, exact selected closures and retained project
history without opening a destination. Add `--install-host-policy` to install a
fresh cached profile from those observations; its output records the source
fingerprints, finite headroom formula, assumptions, limits and installed path.
This is explicit local setup, not a performance guarantee or automatic limit increase.
A subsequent `datum-eda pool migrate DESTINATION` takes the same explicit source
options (`--bundled`, `--footprints`, `--native-pool`, or `--project`) plus
`--actor` and `--purpose`. The destination parent must exist. It preserves originals,
keeps a private durable checkpoint and recovery plan beside the destination, and
publishes a coherent validated fresh store without overwriting another destination.
After interruption use `datum-eda pool migrate DESTINATION --resume`, omitting
source and author options so the frozen job identity is reused. Preflight measurement
does not resolve source conflicts: select a coherent current definition set for each
migration destination. Preserving both conflicting current definitions requires
separate destinations; the migrator never chooses implicit source priority or
rewrites identities. Full-source migration and coherent restoration evidence is
recorded under SQL-M02 in `SHARED_LIBRARY_ASSET_SPEC.md`; SQL-M03 records actual
normal Library author/search/revise/history and existing Project integration.

SQL acquisition verifies the selected generation-qualified closure, including
required contextual owners. It reconciles the new candidate root basis using
only those exact incoming refs, preserves compatible independent roots and all
old immutable records, and leaves the active Project lock/materialization intact.
A shared update still requires deliberately retained coherent dependent revisions
and the existing separate native adoption review; it never substitutes current
heads or relaxes the one-active-revision guard. The actual two-placement preview,
Cancel/Apply, Project Undo/Redo/Save/cold, SQL component/Footprint selection and
SQL-source-absent offline resolution were independently reviewed. Normal offline
DRC retains three existing connectivity errors; persistent artifact generation
refuses that release gate before output, so no generated-output or clean-DRC claim
is made. Existing Project V1/V2/native retained files remain the authority; no V3,
conditional simultaneous-revision feature or new numerical resource guarantee
follows from this implementation.

#### `api/query_surface.rs` — Read-only queries and checks

| Method | Notes |
|--------|-------|
| `inspect_library_candidate` | Inspect a local common-profile candidate directory without opening a Project; report exact closure, declared provenance and review currency without adoption, approval or publication |
| `board` | Borrow the open board |
| `get_board_summary` | Board dimensions and counts |
| `get_components` | All components in the open design |
| `get_net_info` | Full board-net inventory (not a single-net selector) |
| `get_stackup` | Stackup definition |
| `get_unrouted` | Airwires |
| `get_schematic_summary` | Schematic counts and structure |
| `get_sheets` | Schematic sheet list |
| `get_symbols` | Symbol inventory (all-sheets in current slice) |
| `get_symbol_fields` | Fields for one symbol UUID |
| `get_ports` | Hierarchical ports |
| `get_labels` | Net labels |
| `get_buses` | Bus declarations |
| `get_bus_entries` | Bus entry wires (all-sheets form used by daemon/MCP) |
| `get_noconnects` | No-connect markers |
| `get_hierarchy` | Sheet hierarchy |
| `get_schematic_net_info` | Full schematic-net inventory |
| `get_netlist` | Deterministic board/schematic netlist inventory |
| `get_connectivity_diagnostics` | Connectivity diagnostics |
| `get_design_rules` | Resolved rule set |
| `get_check_report` | Unified ERC + DRC report |
| `run_erc_prechecks` | ERC with default config |
| `run_erc_prechecks_with_config` | ERC with explicit `ErcConfig` |
| `run_erc_prechecks_with_config_and_waivers` | ERC with config + waivers |
| `run_drc` | DRC over the requested rule types (connectivity, clearance, track width, via-hole, via-annular, silk-clearance, process-aperture currently) |

#### `api/save_kicad.rs` (and `api/save_kicad/`) — KiCad write-back

Status: **Compatibility**. KiCad save/write-back is an interchange path, not
target authority. Target source writes go through `OperationBatch -> commit()`
and source shards; KiCad emitters become projections/exporters or compatibility
writers.

| Method | Notes |
|--------|-------|
| `save` | Save modifications to a new path |
| `save_to_original` | Save back to the original imported file path |

#### `api/write_ops/basic_mutations.rs` — Basic board mutations

Status: **Current implementation / Migration input**. These methods are useful
operation seeds, but target mutations are typed `Operation` variants committed
through the single journaled `commit()` path.

| Method | Notes |
|--------|-------|
| `delete_component` | Delete one component as one transaction |
| `delete_track` | Delete one track as one transaction |
| `delete_via` | Delete one via as one transaction |
| `move_component` | Move one component (optionally with rotation) |
| `rotate_component` | Rotate one component |
| `flip_component` | Flip one component to a target copper side/layer |
| `set_value` | Set one component value |
| `set_reference` | Set one component reference |

#### `api/write_ops/assign_package_rule.rs` — Assignment / rule mutations

| Method | Notes |
|--------|-------|
| `assign_part` | Assign one part to one component |
| `set_package` | Assign one package to one component |
| `set_net_class` | Set one net class |
| `set_design_rule` | Set one design rule |

#### `api/write_ops/component_replacements.rs` — Component replacement applies

| Method | Notes |
|--------|-------|
| `set_package_with_part` | Replace package and explicit compatible part |
| `replace_component` | Replace one component with explicit package + part |
| `replace_components` | Batched explicit replacements as one transaction |
| `apply_component_replacement_plan` | Apply a unified replacement plan |
| `apply_component_replacement_policy` | Apply a best-candidate policy |
| `apply_scoped_component_replacement_policy` | Apply a scoped policy across matching components |
| `apply_scoped_component_replacement_plan` | Apply a previewed scoped plan |

#### `api/write_ops/undo_redo/` — Transaction reversal

| Method | Notes |
|--------|-------|
| `undo` | Reverse the most recent transaction |
| `redo` | Re-apply the most recent undone transaction |

#### Cross-cutting notes

- `get_net_info` and `get_schematic_net_info` return full inventories
  for the open design, not single-net selectors.
- `get_symbol_fields` is UUID-targeted.
- `get_netlist` returns deterministic board/schematic inventories rather
  than a richer graph object.
- DRC currently covers connectivity, clearance, track width, via-hole,
  via-annular, silk-clearance, and process-aperture checks.
- Native-authoring surfaces (place/edit/delete schematic and board objects,
  forward-annotation lifecycle, routing kernel queries, gerber/drill/BOM/PnP
  exports, route-strategy reporting, GUI review) are exposed through the
  CLI/MCP layers and consume the engine through its `Project` types and
  on-disk native scaffold rather than as additional `Engine::*` methods.
  Surface counts for those layers are tracked separately via
  `cli_project_commands` (220) and `mcp_runtime_methods` (139) in
  `specs/SPEC_PARITY.md`.

### 5.2 Target M2+ Engine API

Status: **Legacy target / Compatibility planning**. This was the pre-product-
mechanics target method surface. New implementation must not add parallel
per-domain commit/save/query authorities here; it should implement Section 0
and expose compatible wrappers where needed.

```rust
pub struct Engine {
    pool: Pool,
    design: Option<Design>,
    undo_stack: Vec<Transaction>,
    redo_stack: Vec<Transaction>,
}

impl Engine {
    // Lifecycle
    pub fn new(pool_path: &Path) -> Result<Self>;
    pub fn import(&mut self, path: &Path) -> Result<ImportReport>;
    pub fn save(&self, path: &Path) -> Result<()>;

    // Pool
    pub fn search_pool(&self, query: &str) -> Vec<PartSummary>;
    pub fn get_part(&self, uuid: &Uuid) -> Result<&Part>;
    pub fn get_package(&self, uuid: &Uuid) -> Result<&Package>;
    pub fn import_eagle_library(&mut self, path: &Path) -> Result<ImportReport>;

    // Queries (read-only)
    pub fn get_netlist(&self) -> Result<Netlist>;
    pub fn get_board_summary(&self) -> Result<BoardSummary>;
    pub fn get_schematic_summary(&self) -> Result<SchematicSummary>;
    pub fn get_components(&self) -> Result<Vec<ComponentInfo>>;
    pub fn get_sheets(&self) -> Result<Vec<SheetSummary>>;
    pub fn get_symbols(&self, sheet: Option<&Uuid>) -> Result<Vec<SymbolInfo>>;
    pub fn get_ports(&self, sheet: Option<&Uuid>) -> Result<Vec<PortInfo>>;
    pub fn get_labels(&self, sheet: Option<&Uuid>) -> Result<Vec<LabelInfo>>;
    pub fn get_buses(&self, sheet: Option<&Uuid>) -> Result<Vec<BusInfo>>;
    pub fn get_bus_entries(&self, sheet: Option<&Uuid>) -> Result<Vec<BusEntryInfo>>;
    pub fn get_noconnects(&self, sheet: Option<&Uuid>) -> Result<Vec<NoConnectInfo>>;
    pub fn get_symbol_fields(&self, symbol: &Uuid) -> Result<Vec<SymbolFieldInfo>>;
    pub fn get_hierarchy(&self) -> Result<HierarchyInfo>;
    pub fn get_schematic_net_info(&self, net: &Uuid) -> Result<SchematicNetInfo>;
    pub fn get_connectivity_diagnostics(&self) -> Result<Vec<ConnectivityDiagnosticInfo>>;
    pub fn get_net_info(&self, net: &Uuid) -> Result<BoardNetInfo>;
    pub fn get_unrouted(&self) -> Result<Vec<Airwire>>;
    pub fn get_design_rules(&self) -> Result<Vec<RuleInfo>>;

    // Checking
    pub fn run_erc(&self) -> Result<ErcReport>;
    pub fn run_drc(&self, rule_types: &[RuleType]) -> Result<DrcReport>;

    // Operations (write)
    pub fn execute(&mut self, op: impl Operation) -> Result<OpDiff>;
    pub fn execute_batch(&mut self, ops: Vec<Box<dyn Operation>>) -> Result<Vec<OpDiff>>;
    pub fn undo(&mut self) -> Result<OpDiff>;
    pub fn redo(&mut self) -> Result<OpDiff>;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
}
```

Target parity note: later milestones still expand the write surface, native
save/export, and richer normalized query contracts. The current implemented
API reflects the active `M2` slice; see `specs/PROGRAM_SPEC.md` and
`specs/MCP_API_SPEC.md`.

## PM053 C01–C03 owning reconciliation — 2026-10-01

[PM053](/docs/decisions/PRODUCT_MECHANICS_053_ELECTRICAL_IDENTITY_AUTHORITY.md) ratifies stable NetId final-state atomic nomination/fallback,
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

### Initial bounded E1 primitives — historical source-unit boundary

The existing substrate/resolver/native-write owners now expose typed electrical
identity records in `DesignModel.electrical_identities`, a pure final-partition
nomination planner, canonical identity builders and explicit Bus distribution
split/merge. Final-state validation, revision guards, staged writes, inverse,
undo/redo and reopen share the existing transaction path. Native pin materialization
separates placed identity from optional library-pin reference; pin queries retain
authored `pin_uuid` and additionally disclose `library_pin_uuid`, using the library
reference for anchor presentation. Old imported IDs and absent provenance remain.

`net_correspondence_status` reports Complete only for current explicit local intent
and, for Implemented, certified pin/pad evidence; it also reports Unverified,
Pending, Mismatch, Stale and Absent. Complete here certifies binding records, not
a complete derived Global Net membership set. No renderer or selection consumer
may substitute this diagnostic for the pending complete query producer.

The transition planner requires immutable complete pre/final groups supplied by
the connectivity owner. It checks nomination/allocation determinism but does not
resolve topology or certify arbitrary caller partitions. No automatic editor
transition integration or complete query/adoption campaign is claimed. E1 remains
in progress; E2–E4, foundation acceptance and native S5A acceptance are separate.

E1 explicit pin adoption writes only the electrical relationship provenance; it
retains placed IDs and representation bytes. Canonical pool object operations now
expose nested pins/pads through the same source-owned object index as reopen,
including bounded update/delete/inverse handling. No source identity is minted
by indexing. Pending/stale/unverified bindings do not acquire complete membership.

The recorded Net anchor reason distinguishes explicit authoring, unclaimed final
allocation, surviving anchor and deleted-anchor fallback. Two active Net records
cannot own one anchor occurrence. See the bounded E1 source/proof/remaining
producer boundary in FOUNDATION_CONSUMER_COMPLETION_PLAN.md (E1-ID-SOURCE-01).

Canonical schematic label/port/Bus/entry deletion reconciles Bus projections
without retiring the semantic declaration. Remaining interface dependencies
require explicit same-batch reconciliation; automatic semantic interface deletion
is not inferred. Net topology transitions still require the complete graph basis.

Owner-authorized E1 sequencing amendment permits the minimum internal complete
occurrence pre/final partition producer and canonical same-batch identity/binding
composition. The earlier source-unit producer exclusion is superseded only at
this internal boundary; public query expansion/new geometry remain outside scope.


### Internal E1 producer and transaction integration — PM053 / DA-A2-E1

`connectivity::occurrence_partition` now materializes complete scalar electrical
partitions from authored wires, pins, junctions, labels and ports, qualified by
ordered SheetInstance UUID paths. It reuses existing segment and label laws;
local labels isolate occurrences, globals union them, and explicit parent-port /
unique child hierarchical-label bindings connect only the parent occurrence.
Missing referenced objects, multiply mapped explicit bindings, cyclic or
unreachable invalid hierarchy refuse; source display names do not replace
instance identity. PM053's optional-interface amendment distinguishes an unbound
child HierarchicalLabel from an invalid reference: it remains in existing local
connectivity and is diagnosed per source UUID/occurrence path. Only a valid
explicit instance membership joins across sheets. Unbind retains both endpoints
and invokes the normal final-state transitions. The bounded unique-child GUI
workflow (`dat-schematic-child-interface-binding-u073`) has focused engine, protocol
and rendering coverage plus independent ordinary GUI Bind/Unbind, cancellation,
Undo/Redo, Save and exact cold-reopen proof. Repeated-source editing and full
hierarchy qualification remain outside this increment. Bus-container display syntax is recognized
without enumerating its range and is not scalar membership authority.

The canonical source owner builds immutable pre/final inputs using materialized
source and the complete operation batch. Normal adopted-source topology commits
compose PM053 nomination, final allocations, retirements and affected bindings
before staging. A fresh allocation is authored once from batch UUID plus ordered
allocation ordinal; no member/name/coordinate digest becomes a NetId. Explicit
transition records must agree with the complete final partition. Explicit invalid
bindings are never silently repaired. Repeated composition agrees with recorded
operations; undo/redo use recorded operations without new allocation.

Topology changes mark affected implemented correspondence Pending, retain board
source, prune deleted terminal evidence, and rebind retired nominees to their
surviving Net. Complete deletion may retain an existing retired Net history endpoint
in a Pending/Mismatch relation; it cannot certify active or complete cross-domain
selection. Existing Bus scalar roles and interface maps follow recorded Net
successors/removal in the same batch without splitting a semantic Bus or assigning
one old board ownership to multiple new logical Nets. Explicitly edited bindings
must already satisfy the final source and refuse otherwise.

Old source acquires identity only through the explicit native adoption builder;
reads and ordinary unadopted edits allocate nothing. Retired schematic Net history
retains that adoption boundary when all members disappear; later authored source
receives fresh identity. Stage validation uses preimage hashes until application
finishes; commit and journaled proposal preview/prediction then use final hashes
for the same revision and recorded transaction identity. No public membership
query, new geometry, renderer identity, startup migration, dependency or
C04–C07/E2–E4/manufacturing work is introduced. Independent E1 review and full
foundation/S5A acceptance remain separate.

E1-IR-01/02 implementation corrections enforce these existing PM053 laws at
unchanged-connectivity and identity-only write boundaries too: adopted schematic
Net identity, surviving anchor and recorded transition provenance cannot be
replaced by incompatible explicit writes; revision-only writes remain lawful.
Recorded undo/redo retains its history exemption. Complete-capable correspondence
validates each terminal against its logical Net's complete current/final occurrence
partition, including the ordered instance path. Diagnostics report Mismatch for
a terminal outside that partition and Unverified if authority is unavailable;
Pending/Mismatch remain explicitly incomplete and do not certify historical or
contradictory evidence. This uses the internal producer, not public query expansion.


### Explicit local scalar declarations — PM053 / a67z

The PM053 local scalar amendment authorizes a nongraphical sheet-owned
`NetDeclaration { uuid, name }`. Its source UUID is distinct from NetId; a qualified
`net_declarations` occurrence forms a singleton scalar partition until explicitly
bound. Bus Entry records an optional qualified declaration occurrence and its wire
contact, joining only that declaration's group. Names select/display declarations;
they introduce no implicit union with Labels/Ports. Ambiguous/colliding names, a
wrong-Bus member target, another member's wire, stale/wrong-sheet targets and member
removal with surviving entries refuse atomically. Native Label/Port create/rename
collisions also refuse; sheets without declarations retain their existing semantics.

The initial authoring boundary is a unique root-sheet occurrence. Entry deletion
removes only its binding; normal complete final partitions determine any split.
Bus drawing deletion removes owned entries/bindings while retaining independent
scalar declarations and semantic Bus lifetime. No declaration rename/delete UI or
unvalidated backend deletion is introduced. Existing PM053 anchor nomination,
lowest-ID merge, retirement and recorded membership remap remain authoritative.
Declaration creation does not implicitly adopt unrelated legacy groups. All births,
source/binding changes and identity transitions share the canonical batch/inverse;
reads and reopen allocate no identity. This is ratified behavior under a67z, not
implementation acceptance or full-foundation qualification.


Each semantic Bus may retain `scalar_declarations`, a set of qualified declaration
source occurrences (old absence defaults to empty; empty sets are omitted). A
declaration-backed member follows its declaration's final scalar group across
merges and every split, including last-entry removal and zero drawing lifetime.
`scalar_nets` records the resolved membership, not competing declaration authority.
Ordinary members retain existing PM053 remapping; remove only the pre-state
declaration-backed memberships before composing their final groups, preserving
other members. Net nomination and identity survival are unchanged. Missing,
wrong-context, ambiguous references or disallowed member collapse refuse. Multiple
Buses independently follow the same declaration; member removal drops only that
Bus's source binding. No names or surviving-entry heuristics reconstruct bindings.

Native net queries and ERC for declaration-bearing source consume the same complete
occurrence partitions and recorded Net IDs, including declaration-only groups.
Partially adopted topology is explicitly unavailable to these complete projections
until the user adopts its remaining groups; creating a declaration does not do so.
Captured ERC jobs retain this qualified net projection with their immutable source.
Legacy import projections are unchanged; no read allocates or repairs identity.


## PM054 C04–C06 owning reconciliation

The owner-ratified [PM054](../docs/decisions/PRODUCT_MECHANICS_054_NOMINAL_COPPER_DERIVED_AUTHORITY.md)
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

### PM054 nominal source/kernel implementation boundary

`board/nominal_geometry` constructs a directed three-point arc with normalized
rational center relative to the authored start and rational squared radius.
All i64 coordinate differences widen to i128 before arithmetic. Rational signs,
products, sums, division and comparisons check every intermediate; common
factors cancel before products. `radical_sign` classifies up to three real
square roots by sign-aware exact squaring, including exact cancellation.
The implemented numerical domain is precisely those inputs whose required
normalized construction/predicate intermediates fit checked i128; range failure
is explicit `ArithmeticRange`, never false separation or guessed contact.
This is an arithmetic capability boundary, not an invented coordinate or latency
budget. Required unsupported fixture/pair rows remain unpassed.

Implemented feature candidates cover round-cap point/segment, directed arc/line
and directed arc/arc comparisons, concentric/coincident and endpoint/interior
features. Inclusive contact and strict clearance use the same exact kernel;
odd-nm widths retain rational halves. Legacy route candidate planners use one source-bound straight-only guard;
legacy arc connectivity and unresolved arc/pad/via/current-fill clearance report
explicit unavailable findings, never a certified pass or chord authority.
Track-to-Track nominal DRC binds capability
failures to both sources. Its existing straight report/fingerprint remains;
rounded straight diagnostics never govern the new classification.
Native Track source and inverse ownership reside in `board_track_source` through
the existing canonical journal dispatcher. BoardRoot 2 declares authored arcs;
legacy files cannot falsely declare arc-bearing schema 1. Display projection
keeps exact authored anchors and one Track identity while flattening only for
rendering. CAM refuses authored arcs by source while C07/M1 remains deferred.
The bounded fill producer also discloses unsupported foreign-arc obstacles
rather than using chord bounds. No new dependency is introduced.

These are partial E2/E4 capabilities. Complete pad/via-span/current-fill pair
integration, authoritative complete components/queries, Zone evolution and
shared subject adoption still require their implementation and focused proof;
no F01–F06, full foundation, S5A or manufacturing acceptance follows here.


PM054 query exposure: `ElectricalSelectionSnapshot` captures the resolved model
and hash-certified source values once through the journal/materialization owner.
Raw source-byte hashes preserve lawful formatting; a differing disk preimage must
replay to the expected canonical hash or capture returns source-bound unavailable.
The snapshot reuses canonical scalar occurrence partitions, stable authored Net
anchors and the existing correspondence certifier. Physical schematic Runs omit
logical label/interface unions. Global Net publication requires complete explicit
binding; pending/mismatched/unverified correspondence returns a typed failure,
not schematic-only partial success. Semantic Bus owns its occurrence-qualified
representations and exposes scalar/interface subjects as related, with no board
Bus projection. Query results carry project/model revision, source basis and
uncapped ordered sets; capture and reads perform no adoption or authored writes.
The later native board/Zone and shared adapter units consume this same snapshot;
the initial exposure alone did not certify those separate capabilities.


PM054 occupied-copper predicates now share rational point/segment candidates
with authored arc predicates. Circle pads accept any rotation; Rect/Oval/
RoundRect pads currently support exact orthogonal rotations and half-nanometer
or ratio-derived rational boundaries. Their occupied outer shape is an exact
rounded box; contained drill discs are empty copper. Vias use annular copper
and the actual ordered conductive stackup span, never numeric layer ranges.
Current simple filled polygons are used as occupied cells; holes remain absent
cells, not authored Zone-outline copper. Invalid/self-intersecting polygons,
invalid arcs (even with an endpoint inside fill), unknown conductive layers or
Net assignment, unsupported nonorthogonal/non-contained-drill pad geometry,
checked arithmetic range and unresolved strict zero-clearance polygon predicates
return explicit capability errors. These restrictions are implementation limits,
not amended requirements or a general geometry acceptance claim.

Nominal arc/pad and arc/via DRC now use these predicates and existing applicable
clearance, source-pair fingerprints and typed failures. Valid boundary equality
is contact but not a strict minimum-clearance violation. The Board-only DRC path
still lacks certified current-fill authority and refuses relevant arc/Zone pairs;
The model-bound DRC entry point now certifies the immutable Board projection and
current generated-fill basis before using filled copper for those pairs. No outline, screen path,
manufacturing approximation or generated semantic identity supplies that authority.

The snapshot now exposes `board_run` through the existing connectivity owner.
It returns the complete same-Net physical component on actual conductive layers,
source-qualified members counted once, and connected current Zone copper cells.
Disconnected same-Net members stay outside Run; foreign-Net contacts are separate
source-pair evidence and never join it. Unknown contacting assignment refuses the
Run. Unavailable foreign geometry makes contact evidence explicitly unavailable,
not short-free. Acquisition checks occupied copper, including arc locus and drill
exclusions; nonpoint multi-component Zone acquisition refuses rather than choosing
an array entry. Current successful empty fill contributes zero copper; absent or
stale fill cannot be replaced by its outline. All queries remain immutable and
expected-revision-bound. Multi-layer placed pad apertures without certified barrel
authority remain unavailable; aperture list, source UUID, Net and drill alone
cannot establish plating. Explicit known connection/span now uses the shared
placed-pad authority described below. Remaining unsupported geometry stays
unverified; these limits do not waive required acceptance.


PM054 Zone qualifiers now bind an authored Zone occurrence to the exact captured
project/revision/source basis and an opaque engine component token. Succession
validates that old token against its original complete physical graph and a
canonical journal-prefix/revision relationship before comparing current copper.
Exact equality compares occupied sides of all rationally split boundary segments;
winding, cell order, decomposition and overlapping redundant cells are immaterial.
No renderer index, generated semantic UUID, overlap, proximity or old hit point
establishes lifetime. Unchanged complete Zone copper certifies mappings through
external same-Net component joins/splits; an exactly unchanged selected region
also qualifies independently. One canonical pure source translation can supply
lineage only when both source endpoints and complete translated fill are verified.
Unique successors rederive complete Runs, splits disclose all successor tokens,
current changed unproved copper returns Unknown, stale/unavailable basis suspends,
and certified current empty or canonical deletion clears. Queries do not themselves
select or resurrect anything; the shared selection lifetime owner must consume
these dispositions. This bounded transform witness does not promise general CAD
lineage, arbitrary rotations or complete nominal foundation acceptance.


The native CLI DRC path now uses `run_with_current_zone_fills_and_waivers`.
It captures the same immutable electrical snapshot as membership queries and
certifies Board identity, stackup, copper objects, Nets and NetClasses against
that source basis. The generated-fill owner alone checks model/source revisions
and successful Filled state. Arc/Zone clearance uses actual current occupied
cells, holes, strict existing rule thresholds and one authored source-pair
fingerprint. Current successful empty fill contributes no copper. Missing, stale,
Unsupported/Unfilled, tampered or mismatched projection basis emits explicit
UnverifiedFillBasis rather than testing an outline or passing an absent peer.
Legacy raw fill maps cannot certify that basis. Existing waiver/fingerprint
finalization and the established straight-geometry checking path remain shared.
The native connectivity checker described below now consumes this same
source/current-fill authority. Unsupported geometry, manufacturing approximation,
complete foundation acceptance and S5A native proof remain uncertified.


PM055 physical Bus Run queries now constrain complete local path connectivity
to the origin's explicit semantic declaration and stable SheetInstance path.
Closed authored path incidence uses full-integer-domain signed-product comparison,
not display names, equal scalar sets, view geometry or interface unions. Results
retain project/revision/source basis, typed origin and separate exact foreign-Bus
contact pairs. Semantic Bus widening includes disconnected/cross-sheet bound
representations. BusEntry.bus is explicit source ownership of attached geometry;
queries include those entries without redundant binding writes and refuse a
conflicting declaration. Scalar wires/Nets and related Bus interfaces remain
related only. Invalid occurrences, ambiguous/missing declaration and unavailable
authored paths return typed failures; queries allocate no authored identity.
The shared native adapter consumes these results; active S5A UI and unsupported
geometry/provider capabilities remain pending.


The existing gui-protocol selection resolver now has one immutable native engine
adapter, shared by board/schematic consumers on model-basis changes. It queries
complete derived subjects on demand and retains full source-qualified electrical,
Board Run and Bus Run projection evidence, including Zone copper/qualifiers and
foreign contacts. Authored identities carry the actual SheetInstance path and
source domain; same-named Board/schematic text and repeated source UUIDs remain
distinct. Source inventories validate captured canonical maps/arrays, not scene
keys. The Board outline reuses its real Board owner UUID with a typed source-slot
class; no generated authored identity is allocated. Owned Bus entries remain
projection geometry and are not separately acquired/counted through a Bus subject.

The shared viewport lifetime service consumes old/new-basis Zone succession:
unique successors rederive, splits/unknown/current-empty/deletion clear with
distinct programmatic explanations, and unavailable basis retains explicitly
stale previous members and the last certified basis. It never replays an old hit
or resurrects cleared selection on undo. A missing binding refuses subject-local
resolution instead of supplying an empty/pruned result. Existing supplied read
projections implement the same resolver interface. The native adapter does not
claim artifact-lifecycle authority, absent authored graphics, active S5A GUI entry,
complete overlay/accessibility acceptance or missing geometry. Those existing
S5A/provider seams remain explicit, not independently implemented selection stores.


PM054 pad source now retains explicit inherited layer-connection facts:
Unknown (legacy omitted), Separate, PlatedThrough and PlatedSpan with actual
stackup endpoints. Imported KiCad pad kind supplies this fact; drill, aperture
list, same Net or UUID never substitutes for plating. Canonical create/set,
identity validation, inverse/replay and reopen preserve the exact typed source.
Known facts adopt BoardRoot feature schema 3 forward-only; later arc writes
preserve the highest adopted feature version. Malformed plated source refuses
atomically. Legacy unknown remains readable without manufactured process facts.

The shared physical graph partitions Separate apertures by actual conductive
layer. A plated group requires positive drill and complete aperture basis for
its declared ordered stackup span; incomplete/unknown span is unavailable.
Run membership counts each source once and also returns exact per-source copper
layer projections. A shared pad UUID cannot join disconnected aperture groups.
No numeric layer ranges, filled drill centers or inferred intermediate copper
establish contact. Unsupported geometry remains explicit; this does not approve
manufacturing approximation, unrestricted pool materialization or full S5A proof.


Native model-bound connectivity DRC now consumes the same complete Net-constrained
physical graph as Run membership. It checks disconnected terminal copper
components and actual separate foreign-Net source contacts, including nominal
arc bulges, current fill cells/holes and explicit pad process/span. Unknown Net
assignment, missing/stale fill, unsupported geometry or mismatched captured Board
projection emits source-bound unavailable authority rather than an airwire/chord/
outline conclusion. Certified empty fill contributes zero copper. Shared Pad UUIDs
on Separate apertures never join components. Foreign contact findings name both
actual authored sources and are deduplicated across the two Net owners.

These findings pass through the existing sort/fingerprint/waiver/summary owner.
Native replay/reopen retains exact findings and source identities without query
writes. The Board-only legacy airwire/diagnostic path remains an estimate and
cannot certify unavailable nominal geometry; native DRC is the qualified entry.
No authored net-tie exception is currently certified. Unsupported required cases,
CAM/T04, independent candidate review and full foundation/S5A proof remain open.


PM057 explicit BoardRoot capability adoption is built through
`api::native_write::board_layout::source_profile::build_adopt_board_source_profile`
and committed through the existing guarded journal path. It records the exact
original UTF-8 board bytes, checks source identity/hash under the write lease,
refuses mixed adoption/design batches, and adopts profile 4 forward-only. Read,
reopen and build do not migrate. Original bytes are history; subsequent graphics
inverse proof starts from the adopted canonical preimage. The typed PM057
graphics source consumer now validates exact tagged geometry and uniquely declared
documentation layers and registers independent source IDs. The native annotation
facade builds guarded Create/Set/Delete; journal inverses retain exact JSON values
and map presence. Promoted object replay restores recorded graphic registrations
through redo and reopened subsequent writes. A current raw hash is a lawful
materialized read basis; noncanonical graphics writes still refuse before staging.
The captured authored-source inventory now includes every registered native graphic;
a missing registration refuses complete inventory. Native scene/selection consumes
recorded UUIDs and geometry, including arc midpoint anchors and hole-aware filled
pointer hits. The existing import facade now composes supported KiCad graphics,
complete ImportMap preimages and existing saved-fill adoption in one canonical
batch after separate profile adoption. Map operations qualify bindings in batch
order. Source refresh reuses recorded IDs and requires unchanged imported geometry;
native edits refuse rather than being overwritten. Graphic-bearing compensation
retains actual post-operation revisions instead of a metadata-only historical hash.
Promoted replay retains each recorded BoardRoot operation advance when an import
changes both outline and stackup; a deduplicated diff is not a revision count.
Saved-fill staging qualifies the pending source overlay against its current
preimage, without replaying adoption onto future hashes.
The existing FS46 manufacturing owner now appends source-qualified graphics to
silkscreen and mechanical outputs. Solid circular apertures stroke exact paths;
certified arcs retain exact centres and sweep; filled polygons retain source
vertices. Circle aperture holes and polygon outline macros preserve transparent
voids without clearing independent overlapping objects. Definitions stay in the
header for existing translation-only panel consumers. The exact subset reader,
semantic comparisons and artifact preview metadata preserve holes and arc offsets.
Out-of-range, nonrobust and uncertified geometry refuses before output replacement;
no sampling, coordinate adjustment or nonzero-deviation allowance is introduced.
The native component facade now prepares PM057 adoption/rematerialization with
actual producer pins and complete correspondences, additions and retirements.
Admission runs under the write lease against canonical bytes and the complete
preimage. Stable correspondence advances Pad revisions without delete/create;
replacement records fresh IDs. Promoted replay reconstructs the actual package
registration kind and explicit legacy-library recovery, including compensation.
Electrical source capture overlays pending pool creates before qualification;
complete existing PM053 certificates alone supply native Pad Net assignment.
Set Part is stale materialization rather than contradictory new correspondence.
Native scene, strict Pad-majority qualification and existing Inspector properties
consume the same recorded per-placement identities and frozen source geometry.
Copper output uses that projection, including exact quarter-turn rectangular
apertures; unsupported rotation refuses without overwriting prior output.
Positive rational-centre CAM/T04, complete native C04 and independent C05/C06
proof remain unfinished. Supported implementation does not accept those gaps.

### FIRST-SYMBOL-WIRE-01 bounded native integration

The native writer registry exposes `datum.schematic.place_symbol` and
`datum.schematic.draw_wire` for the existing asynchronous GUI worker. The engine
owns qualified pool-pin materialization and component binding, shared with the
historical CLI, plus exact cardinal local-pin placement and complete wire-gesture
construction. Required T-junction markers share the wire batch. Manual GUI
provenance preserves Tool/Assistant proposal policy. Revision and transaction-tip
guards qualify these requests before canonical preparation and commit.

The bounded unique-child extension (`dat-schematic-child-circuit-authoring-clq0`)
carries `instance_path` through Symbol/Wire requests and checks that the target
sheet has exactly that one occurrence before building operations. Default empty
paths preserve root callers; wrong, stale and repeated targets refuse. Existing
Reference/Value editing already supplies occurrence qualification and shared owner
repinning. Schematic-only binding inspection now admits a unique child only when
all owner members resolve at that path and no physical counterpart is declared.
The component source schema, deterministic owner IDs and electrical mutation path
remain unchanged. Focused creation/wire/field/refusal/cold-history tests pass.
Independent ordinary GUI verification covers two bound symbols and a connected
pin-to-pin wire in a nested child, field edits, cancellation, four Undo/Redo
steps, preserved parent/sibling source, Save and exact cold reopening.

Only the new native adapters may initialize first Net identities from a complete,
authoritatively empty pre-topology, using the existing final-partition nomination
planner and recorded operations. Missing identities in nonempty historical source
still require explicit adoption; reads never allocate them. No new persistence,
identity rule, import behavior or full authoring acceptance is introduced.

The engine API inventory is maintained in `specs/SPEC_PARITY.md`; its counts
describe the implemented surface and do not establish qualification.

### LIBRARY-VALIDATION-CONVERGENCE — current implementation

`api::native_write::library_definition` owns the manual Padstack input builder,
Footprint pad input checks and payload construction, and resolved Project pool
reference checks. `PadstackDefinitionInput` and `validated_padstack_payload`
preserve optional null apertures, literal `circle`/`rect` aperture arguments with
positive dimensions, positive optional drills, conflicting-input diagnostics
and the existing payload fields.
`FootprintPadDefinitionInput::validate` and `footprint_with_pad` preserve
nonblank pad names without trimming stored names, any positive layer, entered
coordinates, replacement by pad UUID and unrelated footprint payload fields.
`validate_pool_definition_reference` checks pool domain and requested kind
against the resolved model, without introducing a destination-pool restriction.
That lookup does not establish support for additional authored pool paths;
canonical source ownership and materialization restrictions still apply.

Direct Padstack creation and its identical proposal-input profile consume the
same builder. The complete CLI command lifecycles live in
`commands/library/library/padstack.rs`, `proposals/padstack.rs` and
`footprint/pad.rs`. Existing path checks, payload UUID checks, resolver context,
diagnostics, proposal policy and canonical commit/history remain with their
existing owners. Footprint proposals retain their distinct trimmed-name,
layer-first validation and diagnostic profile; they are not unified here.

Manual generic Footprint JSON replacement also consumes
`validate_footprint_replacement_references` before canonical Set. It checks the
existing Package and every pad Padstack against the resolved Project, preserves
the imported payload and unknown fields, and defers malformed schema/shape
diagnostics to their existing owner. The complete replacement lifecycle lives
in `commands/library/library/object_edit.rs`. Automated provenance retains its
proposal requirement; generic create/delete and broad graph admission remain
separate. This repairs existing reference checks without introducing new rules.

Manual generic Footprint JSON creation consumes
`validate_footprint_creation_references`, which reuses the same link checks and
the canonical source owner for path and recursively exposed UUID collision
precedence, including retained extension records. Malformed schema/shape and
source errors remain with canonical admission. `object_create.rs` owns the
complete lifecycle, prepares pool registration and checks references against
the same model before canonical commit. Automated proposal policy and existing
create/inverse/history behavior are retained; no general graph policy is added.

Manual generic Part JSON creation and replacement consume
`validate_part_creation_references` and `validate_part_replacement_references`.
Both check the existing Entity, Package and optional default Footprint/PinPadMap
references against the resolved Project, using the same pool-domain/kind lookup
and Part-qualified diagnostics as typed authoring. Null or omitted optional
links remain accepted; unknown payload fields are retained. Schema and shape
errors remain with canonical admission. Create preserves source-path and root/
leaf collision precedence; Set reuses the canonical source owner's foreign UUID
predicate and permits existing same-owner root/leaf IDs. Both CLI lifecycles
check only manual provenance against the same model passed to canonical commit.
This supplements existing reference integrity without adding map-content,
compatibility, ancestry, placed-update or general graph rules.

`api::native_write::library_pin_pad_map` owns the existing typed manual/proposal
map validator. Manual generic PinPadMap JSON Create and Set consume its creation
and replacement reference guards against the same prepared model used by commit.
The existing nonempty mapping, Part/Entity/gate/Unit/pin and target-pad checks,
duplicate pad and gate/pin diagnostics, and matching Footprint/Part Package rule
are retained. An omitted or null Footprint uses Package pads. Generic admission
defers schema/shape, source ownership and root/leaf collision errors to canonical
admission. It reads original mapping keys after shape admission so alternate UUID
spellings still reach duplicate-pad validation; stored JSON and extension fields
are unchanged. Typed/proposal callers retain their validation order and complete
contextual error chains. This converges existing checks without adding mapping
completeness, normalization, broader graph or compatibility policy.

Manual generic Symbol JSON Create and Set consume
`library_definition::validate_symbol_creation_references` and
`validate_symbol_replacement_references`. They reuse the existing pool-domain,
Unit-kind lookup and Symbol-qualified missing-Unit diagnostic against the same
prepared model. Canonical schema/shape, source ownership and root/leaf UUID
collision errors retain precedence; manual provenance, original JSON and unknown
fields are preserved. An unbound Symbol can retain its Unit or relink to another
existing Unit through canonical edit/history. This adds no bound-gate
compatibility, pin-anchor, completeness or broader graph rule.

Manual Footprint line, rectangle, circle and polygon graphics use the shared
`library_footprint::footprint_graphic_primitive` builder and
`footprint_with_graphic` selected-array append. `FootprintGraphicTarget` selects
existing silkscreen or fabrication data; omitted CLI target retains silkscreen.
The command lifecycle resolves and materializes one model, admits the Footprint
identity, prepares a canonical Set and commits through the existing journal.
Legacy proposal adapters retain their silkscreen profile. Integer geometry checks
and diagnostics retain their existing order; sibling fields and extension JSON
are not normalized. This adds no process geometry, standards derivation, graph
promotion or placed-update policy.

Manual Symbol definition-field replacement uses
`library_definition::symbol_with_fields` to validate the existing field schema
and insert the original ordered JSON array. The existing Set action accepts an
optional fields section for Symbols; omitted section preserves whole-object
admission and diagnostics. The section lifecycle materializes the raw Symbol
from one fresh model, changes only fields and reuses existing reference/source
admission and canonical Set/history. Duplicate field-key values, unknown row
metadata, absent optional defaults and all sibling content remain intact. This
adds no uniqueness, upsert, generic patch, placed-propagation or graph rule.

Manual Symbol graphic correction and removal uses
`library_definition::symbol_with_drawings`. It shares an internal typed-array
admission and raw replacement helper with `symbol_with_fields`; both retain
original array order, repeated entries, extensions and absent optional defaults.
The existing Set section lifecycle selects fields or drawings for Symbols and
changes only that array against the same fresh model and canonical history.
Drawing admission uses the existing six-variant Primitive schema, preserving
whole-object JSON numeric and text semantics. Existing graphic append commands
retain their local geometry/text checks; array replacement introduces no new
positivity, trimming, graphic identity or normalization rule.

Manual Footprint graphic correction and removal uses
`library_footprint::footprint_with_graphics` with the existing
`FootprintGraphicTarget` enum. Existing Set sections select silkscreen or fab
for Footprints. Both consume the same internal typed-array admission and raw
replacement owner as Symbol fields and drawings, preserving existing Symbol
diagnostics. Only the selected collection changes against one fresh model with
existing reference/source admission and canonical Set/history. Raw primitive
order, repeated entries, metadata, absent defaults, pads, courtyard, process and
model data and the other graphics collection remain intact. Existing Primitive
schema admission and append checks retain their separate numeric/text semantics;
this adds no geometry threshold, graphic identity, normalization or propagation
policy.

Manual Padstack copper-aperture replacement uses
`library_definition::padstack_with_aperture` through the existing Set action's
aperture section for Padstacks. The shared internal typed-value admission owner
validates the existing `Option<PadstackAperture>` schema and inserts the original
raw circle, rectangle or explicit null value; existing array wrappers retain
their admission and diagnostics. Only aperture changes against one fresh model
with existing reference/source admission and canonical Set/history. Padstack
UUID, drill, plating, layer span, process and other sibling metadata and absent
defaults remain intact. Whole-object JSON numeric/null semantics and typed Create
checks remain separate; this adds no positivity, drill comparison, manufacturing
threshold, normalization or placed-propagation rule.

Manual Footprint pad-collection replacement uses
`library_definition::footprint_with_pads` through the existing Set action's pads
section for Footprints. Shared typed-value admission validates the existing
`HashMap<Uuid, Pad>` schema and inserts the original raw map; an empty object
clears the collection. Add, edit and removal preserve retained pad identities,
leaf metadata, absent defaults and all non-pad sibling content. The lifecycle
uses one fresh model, existing Package and Padstack reference/source admission
and canonical Set/history. Whole-object map-key/leaf-identity, numeric, layer and
name semantics remain intact; the existing single-pad command retains its
separate checks. This adds no identity, uniqueness, positivity, normalization,
PinPadMap or placed-propagation rule.

At the footprint replacement checkpoint, the engine API inventory was 250 unique public function names, including
the retained earlier inventory drift, definition admission helpers and native
graphic builders. These APIs implement existing reference rules and manual
fabrication, Symbol field authoring, shared graphic editing and Padstack copper
aperture and Footprint pad-collection editing. GUI authoring,
SMD/process/standards policy, native
file-type migration, library adoption and manufacturing qualification retain
their separate authority and acceptance requirements.

### PM061 effective process API ownership

Current implementation: `api::native_write::process` owns profile listing and
pinned selectors, canonical profile Set/Delete, separately guarded process
capability adoption, physical-face association Set, Footprint basis selection
and effective inspection. `board_components::process_update::build_process_update`
constructs explicit reviewed replacement intent. `Operation::Process` carries
these typed process operations through the existing commit/journal path.

The engine resolver owns exact geometry and membership. Bound placements project
frozen snapshots; current inspection reports stale inputs and differences.
Native checks, retained workspace rendering and supported mask/paste CAM share
that authority. Historical capability absence remains unchanged. PM061 and the
native-format/library/manufacturing contracts retain unsupported geometry,
standards and broader qualification boundaries.

Current implementation: `api::native_write::library_gui::build_definition`
prepares finite Footprint and Padstack Create/Set requests for the canonical
project-owned pool. Requests contain explicitly edited fields; edits preserve
untouched raw payload content and merge supported nested Pad/aperture fields
before existing reference/source admission and guarded canonical write
preparation. `process::inspect_materialized_process` resolves disposable
Footprint/Padstack previews through the shared PM061 resolver using authoritative
Project profile revision/hash evidence. Inspection does not mutate the model.
These APIs do not establish ordinary GUI availability or qualification. The
engine API inventory at that checkpoint was 261 unique public function names.

The bounded local-footprint increment `dat-kicad-footprint-library-k0i9` adds
`kicad_footprint_library` source discovery/conversion and the
`kicad_footprint` format to the existing `datum.library.acquire` request. Preview
is read-only; preparation rechecks the selected name and source hash before one
Package/Footprint/Padstack closure and its provenance are committed through the
same writer and journal. Repeated identities refuse rather than updating saved
definitions. This source-library path leaves board/project compatibility import
unchanged.

For a qualified polygon land, carry its exact source vertices through pad rotation, reflection and package rotation once each. Use the occupied terminal contour and conductive layer membership for nominal contact. Propagate unqualified clearance, transform and geometry cases as unresolved.

PM061 also governs source corners finer than whole ppm. The shared resolver validates the declared copper radius and recomputes each enabled resized corner from the exact retained source ratio. Return a source-specific failure if either axis or its corner leaves the qualified domain.

The following records the delivered baseline. The ratified [catalog fidelity amendment](../docs/decisions/PRODUCT_MECHANICS_061_EFFECTIVE_PADSTACK_PROCESS_GEOMETRY.md#catalog-fidelity-amendment-qqq9) extends the contract to source per-edge overrides, exact rounded flashes and physically independent stencil windows. Placement freezes their geometry and face, and CAM must preserve each supported opening or identify the feature preventing output before publication. Delivery evidence for those extensions is tracked separately under qqq9.

Supported native copper includes the exact `round_rect` aperture and frozen
corner ratio. Source conversion preserves supported cardinal geometry or
refuses; it does not turn unsupported pads into rectangles. Explicit source
process overrides are limited to version `20241229`; absent inputs remain
inherited and explicit zero is retained. Required inputs for an enabled paste
opening refuse if inheritance remains partial or the source ratio is nonzero;
suppressed process membership stays suppressed. The footprint-level `solder_paste_margin_ratio` alias is currently unsupported
and refuses explicitly; the supported root spelling is `solder_paste_ratio`. Native rounded process resolution
retains exact radius only at zero offset/ratio; rounded offsets/scaling and
rounded process CAM remain explicit refusals. Source text, 3D and rights limits
remain disclosed rather than becoming qualification. Engine checks retain their
recorded candidate scope. Separate independently accepted ordinary App proof
(`run04`, frozen M candidate) covers installed R0603 acquisition, cancel, history
and Save/cold reopen; full library qualification remains separate.


### Complete root-sheet annotation API

`api::native_write::schematic_project_annotation::preview` qualifies the complete
supported root-sheet census and returns a typed `ProjectAnnotationSummary`;
`change_count` counts its reviewed reference changes. The existing native Proposal
lifecycle carries `CreateProjectAnnotation` into one atomic canonical batch.
Shared qualification, numbering, source receipts and history preserve the existing
sheet-only annotation and field-table behavior. Hierarchy, repeated sources,
physical/cross-sheet owners and stale or invalid participants refuse the complete
action. Ordinary GUI behavior is independently verified in
`dat-schematic-project-annotation-ncy0`: complete two-root review, cancellation,
one atomic design acceptance, Undo/Redo, no-op, Save and exact cold reopening.
This bounded result does not qualify hierarchy or unsupported owner families.
The derived API inventory at that checkpoint contained 276 unique public function
names, including that increment's `change_count` addition.


### Blank child-sheet Proposal API

`api::native_write::schematic_child_sheet::parent_occurrence` qualifies one exact
unique parent path, including an empty or uniquely placed child sheet.
`preview_source` returns the immutable planned blank source and typed summary for
the shared placement preview. `CreateChildSheet` on the existing native Proposal
lifecycle composes the existing sheet, definition and instance create operations
into one atomic design batch. No new Operation, generic verb or private writer is
introduced. Repeated parents, invalid identities, destination collisions and stale
requests refuse; acceptance rechecks the complete recorded batch.

Proposal-only metadata preserves its authored input revision through history.
Mixed design/Proposal batches still compute a new design revision, and actual
intervening design edits invalidate stale acceptance. Focused canonical tests and
the real-project cold-history regression cover creation, cancellation, exact
inverse files and these revision boundaries. Independent ordinary GUI verification
for `dat-schematic-create-child-sheet-g28d` covers shared name/pose/Proposal controls,
cancellation, atomic creation, Undo/Redo, nested creation after history, qualified
navigation, Save and exact cold reopening. The derived inventory
now has 278 unique public function names, pinned in `specs/SPEC_PARITY.md`.

### Initial connected PCB transfer — current implementation

The bounded native root-sheet transfer API adds `plan_transfer` and
`TransferPlan::ready_count` for read-only explicit-choice review, and
`prepare_transfer` for the one canonical initial-create batch.
`component_instances::initial_package_binding` contributes a guarded CI update;
it is not a second writer. The `datum.schematic.transfer_to_pcb` and
`datum.pcb.prepare_footprint_sources` native-write producers preserve separate
explicit source preparation, current revision/tip guards, CI identity, mapped
Pad/Net evidence and canonical history. Declared counterparts remain unchanged.
The captured-source `unrouted_display` query reuses the existing display estimate
and filled-zone projection, with unavailable-source feedback; it does not grant
nominal-connectivity, ECO, imported/repeated-hierarchy or full qualification
acceptance. See `dat-initial-connected-pcb-transfer-mbzh` and the existing Library
contract/delivery record for the actual bounded ordinary-App proof.

### Native Symbol alignment and units replay — current implementation

`schematic_alignment::plan_alignment` captures one complete native Symbol set in
a unique sheet occurrence. Authenticated placed library body extents determine
the six Horizontal/Vertical edge or center presets against selection bounds;
captions, pin labels, attached wires and placement origins do not define those
extents. Current support includes rectangles, circles, round-capped lines and
zero-width polygons at supported cardinal poses. Missing or unsupported extents,
locked members, fractional-nanometer translations and overflow refuse the set.
`SymbolMoveSetBasis::destination_positions` translates each Symbol with its pins
and positioned fields, then uses the existing complete contact solve and guarded
raw-preserving writer. Preview and `datum.schematic.align_symbols` acceptance
share the plan; distribution and other references remain unavailable.

Project-manifest materialization replays a recorded units initialization onto
promoted source without treating it as a second live initialization. The live
builder and inverse preimage admission still reject duplicate initialization.
Focused native source/history tests cover Symbol births, later writes, units
updates, cold loaded history, Undo/Redo and byte-exact duplicate-init refusal.
These outcomes support the active practical-capture goal; they do not establish
its completion or full schematic qualification.

### Native Symbol block clipboard — current implementation

`DesignClipboardBundle` retains the existing Wire/Junction representation and
adds optional typed captured Symbol sources. `prepare_placement` authenticates
those same-project source objects and refreshes project-wide reference
reservations without replacing the captured definitions or component choices.
The shared annotation prefix/lowest-free discipline allocates new references.
Common checked cardinal pose transforms retain raw Symbol/field payloads while
remapping new physical Symbol, pin and field identities and typed owned refs.

The existing design-edit builder adds ordinary schematic-only component births
through the current-model placement contributor. Its shared pure CI constructor
also defines immutable receipt comparison; a recorded Part revision is never
new-placement admission. Current dependencies, source membership, Part/Gate
choices and complete target scope are revalidated before application. The kernel
computes electrical membership and lineage from the new graph; clipboard data
supplies no old Net identity or PCB ownership. Eligible ordinary single-gate
owners have one primary role without a custom label or package role. Multi-gate,
board-bound, local override, foreign, unavailable or changed sources refuse as a
whole. Symbol Cut and existing-Symbol transforms are not enabled through this
wiring-edit intent; normal Symbol Move remains its existing shared path.

The ordinary App proof covers two selected resistor Symbols and their internal
Wire, rectangle/lasso acquisition, Copy/Paste and presented contextual Duplicate,
visible field preservation, preview/cancel, atomic history and Save/restart.
It is bounded practical-capture evidence, not whole-editor or release acceptance.
