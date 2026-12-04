# Native Format Specification

Interactive production checkpoints and compatibility after interrupted Save follow [PM072](../docs/decisions/PRODUCT_MECHANICS_072_PROJECT_WORKING_SESSION_SAVE.md). Timed recovery lives in user state.


## 1. Purpose

Defines the on-disk representation for native projects introduced in `M4`.

This specification owns:
- native project directory structure
- file boundaries
- per-file schema contracts
- persistence of authored versus derived data
- schema versioning
- migration rules
- imported-project persistence rules after conversion to native format

This specification does not own:
- canonical in-memory types
- engine API semantics
- import fidelity rules
- MCP/CLI command surfaces

Those remain in:
- `specs/ENGINE_SPEC.md`
- `specs/IMPORT_SPEC.md`
- `specs/MCP_API_SPEC.md`
- `specs/PROGRAM_SPEC.md`

The deterministic serialization contract remains controlled by
`docs/CANONICAL_IR.md`.

---

## 2. Scope

This specification defines:
- `project.json`
- native schematic persistence
- native board persistence
- rules persistence
- checking settings persistence
- output/export settings persistence
- pool references and project-local pool behavior
- import-sidecar persistence rules for converted projects

Deferred until needed:
- collaboration/locking semantics beyond single-writer assumptions
- variant editing semantics beyond data-model persistence
- advanced migration tooling UX

---

## 3. Design Principles

- The native format is a direct serialization of the canonical IR.
- Authored data is persisted; derived data is recomputed unless explicitly
  marked as cache.
- File layout should favor diffability, mergeability, and partial loading.
- Relative paths are preferred inside the project directory.
- The same authored data must produce byte-identical file content on every run.

For the owner-directed persistent library target, these determinism guarantees
apply to canonical JSON/portable records and logical SQLite content, not physical
SQLite file/page/WAL byte layout. Declared native library stores retain their
authored engineering JSON inside SQLite under PM066 and SHARED_LIBRARY_ASSET_SPEC
section 9; they are not derived caches of external library files.

---

## 4. Project Layout

A native project is a directory containing:

```text
myproject/
├── project.json
├── schematic/
│   ├── schematic.json
│   ├── sheets/
│   │   ├── <uuid>.json
│   │   └── ...
│   └── definitions/
│       ├── <uuid>.json
│       └── ...
├── board/
│   └── board.json
├── pool/                     # optional project-local pool
│   ├── units/
│   ├── entities/
│   ├── symbols/
│   ├── packages/
│   ├── padstacks/
│   ├── parts/
│   ├── models/               # behavioural-model files (IBIS / SPICE / Touchstone / IBIS-AMI / thermal)
│   │   ├── ibis/
│   │   ├── spice/
│   │   ├── touchstone/
│   │   ├── ami/
│   │   └── thermal/
│   └── pool.sqlite
├── rules/
│   └── rules.json
├── settings/
│   ├── checking.json
│   └── output.json
└── .ids/
    └── <original_filename>.ids.json
```

Required:
- `project.json`
- `schematic/schematic.json`
- `board/board.json`
- `rules/rules.json`

Optional:
- `pool/`
- `settings/checking.json`
- `settings/output.json`
- `.ids/`

Path rules:
- paths inside project metadata must be relative to the project root
- absolute paths are allowed only for external pool references in `project.json`
- UUID-keyed filenames use lowercase hyphenated UUID strings

---

## 5. File Ownership

### 5.1 Authored Data

Persisted authored data includes:
- schematic root metadata
- sheet definitions
- sheet instances
- sheets and their authored contents
- board authored objects
- rules
- waivers
- variant selections
- project metadata
- pool references

### 5.2 Derived Data

Derived data is not canonical and must not be treated as authored truth.

Not persisted as canonical authored state:
- board connectivity graph
- schematic connectivity graph
- airwires
- DRC findings
- ERC findings
- copper fill geometry
- routability caches

Optional future caches may be persisted, but they must be marked as derived and
safe to discard.

### 5.2.1 ZoneFill Generated Evidence

Native board copper-pour boundaries are authored as `board.zones`; generated
filled copper is not authored board truth. The current native generated-evidence
path for zone fills is:

```text
.datum/
└── zone_fills/
    └── <zone_uuid>.json
```

Each file is a `ZoneFill` record owned by the engine substrate with
`schema_version: 2` (legacy 1 remains readable), `zone_id`, `state`, `source_zone_revision`,
`model_revision`, `islands`, and optional `provenance`. The filename UUID must
match `zone_id`; journaled `SetZoneFill` validates the same id before staging.
Resolver materialization classifies these shards as
`SourceShardKind::ZoneFill`, `SourceShardTaxon::ZoneFill`, and
`SourceShardAuthority::GeneratedEvidence`.

`state = "filled"` may carry closed, non-degenerate, non-self-intersecting
polygon islands. Version 2 also permits zero islands with successful producer
provenance and exact source/model basis; legacy version 1 Filled must remain
nonempty. `state = "unfilled"` and `state = "unsupported"` carry no
islands. `state = "stale"` marks persisted evidence whose recorded
`model_revision` or `source_zone_revision` no longer matches the resolved
project. Missing persisted evidence for an authored zone resolves as an
`Unfilled` in-memory record; it is not promoted to disk until an explicit
producer writes generated evidence.

Native KiCad board adoption also produces validated saved-fill evidence under
[PM056](../docs/decisions/PRODUCT_MECHANICS_056_IMPORTED_ZONE_FILL_ADOPTION.md),
with authored boundaries separate from complete saved copper, source provenance
and final native revision binding in one canonical batch. It does not run a
refill or silently revive stale evidence. The native solver producer is
`datum-eda check fill-zones` / MCP `datum.check.fill_zones`. It computes the
bounded native solver slice, commits `SetZoneFill` generated-evidence
operations with undo/redo inverses (`DeleteZoneFill` or restoration of the
previous payload), and never writes `.datum/zone_fills` directly from CLI code.
`datum.query.zone_fills` exposes resolver-derived state. Copper projection,
DRC, connectivity, and manufacturing export may consume only current
`Filled` islands; authored zone boundaries with missing, stale, unsupported, or
unfilled evidence emit no copper.

### 5.3 Cross-File References

- Core project cross-file references retain UUID identity, with managed library
  revisions pinned by the existing ProjectLibraryLockV1 contract. Global library
  SQL does not require a new project format; section 9.0 defines acquisition.
  Conditional project-V3/occurrence contracts in section 9.D/K/M add exact feature
  and occurrence contexts only after their scope is justified and selected.
  UUID-to-latest lookup never replaces a pinned library revision.
- Human-readable names are attributes, not reference keys.
- Legacy JSON file references retain their UUID contracts. V3 database-backed
  library sources use the declared LibrarySourceLocatorV2 and retained exact
  dependency closure, with persisted project-local ObjectId mappings for native
  projection. Portable IDs are not rewritten to hide revision conflicts.
- A dangling cross-file reference is a validation error.
- The product-facing native-project validation surface for these errors is
  `project validate <dir>`.

---

## 6. Schemas

Every native file must contain `"schema_version": <int>` at the document root.
Schema-version compatibility is reported by `project validate <dir>`.

This JSON-root rule applies to native JSON documents, not opaque models or the
explicitly declared SQLite library store. The latter declares application_id,
user_version and store_metadata schema/UUID/profile under section 9.A/B of the
shared library specification. Core project files stay in their supported V1/V2
formats; a typed project-store locator is only part of the conditional V3 design.
Do not parse SQLite bytes as a JSON shard or infer schema from a filename.

### 6.1 `project.json`

Purpose:
- project manifest
- top-level metadata
- references to schematic, board, rules, and settings
- pool search path ordering

Schema:

```json
{
  "schema_version": 1,
  "uuid": "project-uuid",
  "name": "My Project",
  "pools": [
    { "path": "pool", "priority": 1 },
    { "path": "/shared/team-pool", "priority": 2 }
  ],
  "schematic": "schematic/schematic.json",
  "board": "board/board.json",
  "rules": "rules/rules.json",
  "settings": {
    "checking": "settings/checking.json",
    "output": "settings/output.json"
  }
}
```

Rules:
- `uuid` identifies the project, not the schematic or board
- the manifest carries no wall-clock `created`/`modified` timestamps:
  per the § 7 determinism invariant, identical authored data must
  serialize byte-identically on every save/platform/run, which any
  wall-clock field would violate
- `pools` are ordered by `priority`; lower numeric priority wins
- missing optional settings files are allowed if omitted from `settings`
- `project validate` checks declared pool directories when present. For
  `units`, `symbols`, `entities`, `parts`, `packages`, `padstacks`, and
  `pin_pad_maps` JSON shards it requires document-root `schema_version: 1`,
  filename/payload UUID parity, and deterministic dangling-reference findings
  for the first logical library graph: `Symbol.unit`, entity gate
  `unit`/`symbol`, package pad `padstack`, `Part.entity`, `Part.package`,
  legacy `Part.pad_map` pad/gate/pin links, `pin_pad_maps[*].part`, and
  `pin_pad_maps.mappings` pad keys plus `{gate, pin}` values against the
  referenced part. Runtime part-compatibility signatures
  and component-pad net remapping prefer `Part.default_pin_pad_map` resolved
  through `pool/pin_pad_maps` when valid, then fall back to legacy
  `Part.pad_map` for migration/import compatibility. This is current
  implementation evidence, not the full target authority model: `Footprint`
  geometry and first-class `PinPadMap` validation must move into the engine
  library graph.
- Journaled `CreatePoolLibraryObject` and `SetPoolLibraryObject` enforce the
  first write-time schema gate before staging authored pool shards:
  document-root `schema_version: 1`, UUID/path/kind parity, canonical pool
  struct deserialization for `units`, `symbols`, `entities`, `parts`,
  `packages`, `footprints`, `padstacks`, and the first `pin_pad_maps` envelope
  shape. `Footprint` is the canonical land-pattern payload; package land-pattern
  fields remain readable only for import and compatibility fallback.

### Library foundation target schema

The `polygon` Padstack aperture preserves a filled pad-local `boundary` and `anchor_diameter_nm`. Its corresponding named undrilled SMD pad retains its own terminal identity and position. Verify the simple boundary and contained circular anchor on acquisition and on decode before physical use. Freeze these records through revisions, placement, reopening and replay. Refuse unsupported source geometry when the occupied union cannot be preserved.

A source-precision Padstack aperture uses `source_round_rect { width_nm, height_nm, corner: { ratio_decimal, copper_radius_nm } }`. Retain the decimal token through materialization, revisions and replay. Decode and validate both dimensions and independently rederive the physical radius under PM061 before use. The bound component carries the same tagged corner and dimensions. An additional ppm field on this aperture is ambiguous and must refuse.

**Bounded local-footprint implementation (`dat-kicad-footprint-library-k0i9`).**
The current typed Padstack aperture also accepts
`round_rect { width_nm, height_nm, rratio_ppm }`: positive dimensions and a
radius ratio from 0 through 500000 ppm. Radius is retained exactly as
`min(width_nm, height_nm) * rratio_ppm / 1000000`. Existing Circle/Rect payloads retain their
meaning. Bound rounded placed-Pad records retain an explicit optional
`roundrect_rratio_ppm` and the matching frozen aperture; a missing or changed
rounded ratio refuses rather than borrowing a default. Producers omit the field
for newly materialized Circle/Rect records; existing absent values remain readable.
This bounded addition retains the
existing declared file/profile versions; it is not a migration or an assertion
that older readers support the new aperture variant.

Local KiCad footprint acquisition writes one Package, its Footprint and required
Padstacks through the existing atomic pool writer, with source hash/provenance,
original footprint text and Import Map identities retained in canonical history.
Missing process inputs remain unresolved. Exact rounded effective geometry is
currently limited to zero offset and zero paste ratio; unsupported rounded
offsets/scaling and rounded process CAM output refuse. Engine proof applies at
the task's recorded candidate only. Independently accepted bounded ordinary App
proof (`run04`, frozen M candidate) covers installed R0603 search/preview/cancel,
explicit acquisition, Undo/Redo, Save and cold reopen with exact canonical
geometry/provenance retained; it does not establish full library qualification.

The native library target is governed by
`docs/decisions/PRODUCT_MECHANICS_008_LIBRARY_COMPONENT_SYSTEM.md` and
`docs/contracts/LIBRARY_AUTHORING_TOOL_CONTRACT.md`. Current package-compatible
footprint handling is a migration bridge only. The canonical pool graph must
serialize these object boundaries:

- `Package`: component body/package-family data. Required fields:
  `schema_version`, `uuid`, `object_revision`, `display_name`, package family,
  mounting style, body dimensions/tolerances, body height, terminal definitions,
  provenance/review/lifecycle state, and optional package-level model refs. It
  must not be the authoritative owner of PCB land-pattern pads, courtyard,
  silkscreen, paste, or solder-mask openings.
  Current compatibility note: the engine can now deserialize body-only packages
  and explicit package terminals, while legacy `pads`/`courtyard`/`silkscreen`
  package fields remain accepted for import/materialization compatibility until
  those paths are migrated to `Footprint`.
- `Footprint`: PCB land pattern. Required fields: `schema_version`, `uuid`,
  `object_revision`, `package_ref`, `display_name`, origin, pad records
  referencing `padstack_ref`s and package terminals, courtyard/fab/silkscreen/
  assembly/mechanical primitives, process-aperture policy, standards basis,
  deviations, provenance/review/lifecycle state, and optional footprint-level
  model refs.
- `Padstack`: reusable pad/process primitive. Required fields:
  `schema_version`, `uuid`, `object_revision`, layer span, copper apertures,
  drill definition, plated/non-plated state, annular policy, thermal/anti-pad
  policy, mask policy, paste policy, unknown/import-preserved process states,
  provenance/review/lifecycle state, and standards/deviation metadata when
  derived from a known basis.
- `PinPadMap`: first-class logical-to-physical binding. It is gate-aware:
  canonical mapping rows are `pad -> {gate, pin}` rather than `pin -> pad`.
  Required fields:
  `schema_version`, `uuid`, `object_revision`, `entity_ref`, `symbol_ref` when
  symbol-specific mapping matters, `package_ref`, `footprint_ref`, mapping rows
  from physical pads to `{gate, pin}` logical bindings, optional electrical
  role and variant condition, provenance/review/lifecycle state, and conflict
  diagnostics for duplicate, open, shorted, stale, or missing mappings.
- `Part`: purchasable/selectable component. Required fields:
  `schema_version`, `uuid`, `object_revision`, `entity_ref`, default
  `package_ref`, default `footprint_ref`, default `pin_pad_map_ref`, MPN/value/
  manufacturer/lifecycle/parametric/orderable/supply-chain fields, optional
  model attachment refs, provenance/review state, and compatibility import data.
  Legacy `Part.pad_map` may seed a `PinPadMap` during migration but is not the
  target authority for schematic-to-PCB binding.
- `ModelAttachment`: governed attachment record or governed content object with
  `schema_version`, `uuid`, `object_revision`, target object ref, role, format,
  content hash, source/provenance, transform or simulation binding metadata,
  encrypted/opaque-content policy, review state, and lifecycle.

Validation tiers:
- Commit-time validation rejects malformed object identity, unsupported schema
  versions, stale object revisions, bad UUID/path/kind parity, and references
  that cannot be resolved in the current library graph for strict fields.
- Resolver diagnostics report shadowed objects, duplicate UUIDs across pool
  layers, missing optional references, imported unknown-basis process data,
  stale model blobs, and non-fatal compatibility migration issues.
- `project validate` runs the full dependency graph and standards/process checks
  without mutating the project.
- Typed unit-pin authoring mutates the `Unit.pins` map through the same
  `SetPoolLibraryObject` gate, rejecting duplicate pin IDs, blank names, and
  unsupported pin-direction enum values before the staged shard is promoted.
- Typed package authoring can now create body-only `Package` records without
  package land-pattern pads. Legacy `--pad` / `--padstack` compatibility input
  remains accepted for old scripts and mutates the legacy `Package.pads` map
  only when supplied, rejecting duplicate pad IDs, blank names, missing
  padstacks, and nonpositive layer ids before the staged shard is promoted.
  Runtime board pad regeneration prefers first-class `Footprint` pads and uses
  `Package.pads` only as fallback when no usable footprint is resolved.
- Legacy typed package-pad mutation is now a compatibility entry point into
  Footprint authority: `set-pool-package-pad` requires exactly one
  package-linked `Footprint` in the requested pool and writes
  `Footprint.pads`, leaving legacy `Package.pads` unchanged. New land-pattern
  pads should be authored directly with `set-pool-footprint-pad`.
- Typed first-class footprint authoring creates `Footprint` pool objects tied
  to existing `Package` records and mutates `Footprint.pads` through the same
  gate, rejecting missing packages, missing padstacks, blank pad names, and
  nonpositive layer ids before the staged shard is promoted.
- Typed first-class footprint-courtyard authoring mutates
  `Footprint.courtyard` through the same gate, accepting rectangular min/max
  nanometer bounds when they form nonzero width and height, or a closed polygon
  from `--vertices "x,y;x,y;..."` when at least three vertices parse cleanly,
  before the staged shard is promoted.
- Typed first-class footprint-silkscreen authoring mutates
  `Footprint.silkscreen` through the same gate, appending `Primitive::Line`,
  `Primitive::Rect`, `Primitive::Circle`, or `Primitive::Polygon` entries and
  rejecting zero-length lines, zero-area rectangles, non-positive circle radii,
  malformed or underspecified polygons/polylines, and non-positive stroke
  widths before the staged shard is promoted.
- Compatibility typed package-courtyard authoring is now a package-named
  Footprint authority shim: it requires exactly one package-linked `Footprint`
  in the requested pool and mutates `Footprint.courtyard`, leaving legacy
  `Package.courtyard` unchanged. Rectangular min/max nanometer bounds must form
  nonzero width and height; polygon vertices must parse cleanly and contain at
  least three points before the staged shard is promoted.
- Compatibility typed package-silkscreen authoring is now a package-named
  Footprint authority shim: it requires exactly one package-linked `Footprint`
  in the requested pool and mutates `Footprint.silkscreen`, leaving legacy
  `Package.silkscreen` unchanged.
- Compatibility typed package-silkscreen line authoring appends one
  `Primitive::Line` to `Footprint.silkscreen` and rejects zero-length endpoints
  or non-positive stroke widths before the staged shard is promoted.
- Compatibility typed package-silkscreen rectangle authoring appends one
  `Primitive::Rect` to `Footprint.silkscreen` and rejects zero-area bounds or
  non-positive stroke widths before the staged shard is promoted.
- Compatibility typed package-silkscreen circle authoring appends one
  `Primitive::Circle` to `Footprint.silkscreen` and rejects non-positive
  radius or stroke width before the staged shard is promoted.
- Compatibility typed package-silkscreen polygon/polyline authoring appends one
  `Primitive::Polygon` to `Footprint.silkscreen` from
  `--vertices "x,y;x,y;..."` plus `--closed true|false`, persisting vertices,
  closed state, and `width_nm`, and rejecting malformed vertices, nonpositive
  widths, too few vertices, or closed polygons with fewer than three vertices
  before the staged shard is promoted.
- Compatibility typed package-silkscreen arc authoring appends one
  `Primitive::Arc` to `Footprint.silkscreen`, persisting center, radius, start
  angle, end angle, and stroke width, and rejecting non-positive radius or
  stroke width before the staged shard is promoted.
- Compatibility typed package-silkscreen text authoring appends one
  `Primitive::Text` to `Footprint.silkscreen`, rejecting blank text, and
  persisting authored position and rotation before the staged shard is
  promoted.
- Typed package 3D model authoring mutates `Package.models_3d` through the
  same gate, appending one `ModelRef` from `--model-path` plus optional
  `--transform-json`, persisting both the relative path and parsed transform,
  and rejecting blank, absolute, or traversal model paths and malformed
  transform JSON before the staged shard is promoted.
- Typed symbol line authoring mutates `Symbol.drawings` through the same gate,
  appending one `Primitive::Line` and rejecting zero-length endpoints or
  non-positive stroke widths before the staged shard is promoted.
- Typed symbol rectangle authoring mutates `Symbol.drawings` through the same
  gate, appending one `Primitive::Rect` and rejecting zero-area bounds or
  non-positive stroke widths before the staged shard is promoted.
- Typed symbol circle authoring mutates `Symbol.drawings` through the same
  gate, appending one `Primitive::Circle` and rejecting non-positive radius or
  stroke width before the staged shard is promoted.
- Typed symbol polygon/polyline authoring mutates `Symbol.drawings` through the
  same gate, appending one `Primitive::Polygon` from
  `--vertices "x,y;x,y;..."` plus `--closed true|false`, persisting vertices,
  closed state, and `width_nm`, and rejecting malformed vertices, nonpositive
  widths, too few vertices, or closed polygons with fewer than three vertices
  before the staged shard is promoted.
- Typed symbol arc authoring mutates `Symbol.drawings` through the same gate,
  appending one `Primitive::Arc`, persisting center, radius, start angle, end
  angle, and stroke width, and rejecting non-positive radius or stroke width
  before the staged shard is promoted.
- Typed symbol text authoring mutates `Symbol.drawings` through the same gate,
  appending one `Primitive::Text`, rejecting blank text, and persisting authored
  position and rotation before the staged shard is promoted. This makes
  `Symbol.drawings` authoring explicitly support `Line`, `Rect`, `Circle`,
  `Text`, `Arc`, and `Polygon` primitives in the native library format.
- Typed symbol pin-anchor authoring mutates `Symbol.pin_anchors` through the
  same gate, setting one unit-pin UUID to a symbol-local nanometer position and
  rejecting missing units or pins before the staged shard is promoted. Placing a
  schematic symbol with `--lib-id` set to a pool symbol UUID materializes
  placed `SymbolPin` entries from those anchors while preserving arbitrary
  non-UUID `lib_id` strings as unresolved compatibility identifiers.
- Typed package 3D-model authoring appends typed `ModelRef` objects to
  `Package.models_3d` through the same gate, deriving or accepting
  `ModelFormat`, constructing typed `Transform3D` translation/rotation/scale
  values, rejecting blank/absolute/traversal paths, unsupported formats,
  malformed transform JSON, and nonpositive scale values before the staged
  shard is promoted.
- Typed package body-height authoring mutates or clears
  `Package.body_height_nm` and `Package.body_height_mounted_nm` through the
  same gate, rejecting empty no-op requests and nonpositive heights before the
  staged shard is promoted.
- Typed part metadata authoring mutates the existing `Part` shard through the
  same gate, preserving omitted fields while updating supplied `mpn`,
  `manufacturer`, `manufacturer_jep106`, `value`, `description`, `datasheet`,
  and `lifecycle` values, and rejecting empty no-op requests, unsupported
  lifecycle enum values, or out-of-range JEP106 manufacturer codes before the
  staged shard is promoted.
- Typed part parametric authoring mutates the `Part.parametric` map through the
  same gate in explicit `merge` or `replace` mode from repeatable `key=value`
  entries, rejecting malformed entries, blank keys, duplicate request keys, and
  unsupported modes before the staged shard is promoted.
- Typed part orderable-MPN authoring mutates the `Part.orderable_mpns` list
  through the same gate in explicit `merge` or `replace` mode from repeatable
  MPN values, rejecting blank values, duplicate request MPNs, and unsupported
  modes before the staged shard is promoted.
- Typed part packaging-option authoring mutates the `Part.packaging_options`
  list through the same gate in explicit `merge` or `replace` mode from
  repeatable JSON objects matching `PackagingKind` / `PackagingOption`,
  rejecting malformed JSON, schema-invalid options, duplicate request options,
  and unsupported modes before the staged shard is promoted.
- Typed part behavioural-model authoring mutates the
  `Part.behavioural_models` list through the same gate in explicit `merge` or
  `replace` mode from repeatable JSON objects matching `ModelAttachment`,
  rejecting malformed JSON, schema-invalid attachments, duplicate request
  attachments, invalid model-name/provenance strings, inconsistent encryption
  metadata, and unsupported modes before the staged shard is promoted.
- Typed part model attachment authoring copies a source behavioural-model file
  into `pool/models/<role>/<sha256>.<ext>`, derives deterministic model and
  attachment UUIDs from the hash/target part, and appends the generated
  `ModelAttachment` through typed `AttachPoolPartModel` substrate operations.
  Typed part model detach removes matching attachment edges by attachment UUID
  or model UUID through typed `DetachPoolPartModel` substrate operations. Undo
  restores the part attachment list exactly and intentionally retains the
  content-addressed blob; broader blob garbage-collection policy remains
  additive target work.
- Typed part thermal authoring mutates or clears the optional `Part.thermal`
  object through the same gate from supplied `ThermalSpec` fields, rejecting
  empty no-op requests, malformed/non-negative numeric values, blank
  references, and schema-invalid thermal objects before the staged shard is
  promoted.
- Typed part supply-chain authoring mutates or clears the derived
  `Part.supply_chain_offers` cache and `Part.last_supply_chain_check`
  timestamp through the same gate from repeatable `SupplyOffer` JSON objects
  and a checked-at timestamp string, rejecting empty no-op requests, malformed
  JSON, schema-invalid offers, blank distributor/link/currency values, zero
  quantity breaks, negative prices, and duplicate request offers before the
  staged shard is promoted.
- Typed part tag authoring mutates the `Part.tags` list through the same gate
  in explicit `merge` or `replace` mode from repeatable tag values, rejecting
  blank values, duplicate request tags, and unsupported modes before the staged
  shard is promoted.
- Typed first-class PinPadMap authoring creates and updates `pool/pin_pad_maps`
  records through the same gate using canonical `pad_uuid:gate_uuid:pin_uuid`
  mappings. The compatibility shorthand `pin_uuid:pad_uuid` is accepted only
  when the pin resolves to exactly one entity gate. Authoring rejects duplicate
  request pads, duplicate gate/pin pairs, missing entity gates or pins, missing
  first-class footprint pads when `footprint` is present, missing legacy package
  pads when no footprint is present, and footprint/package mismatches before the
  staged shard is promoted.
  Read-side validation also recognizes historical persisted pin-keyed JSON rows
  (`pin_uuid: pad_uuid` or `pin_uuid: { "pad": pad_uuid }`) under the same
  exact-one-gate constraint; pins shared by multiple entity gates are reported
  as ambiguous and are never silently resolved.
  Runtime part compatibility and board pad-net remapping consume these records
  first through `Part.default_pin_pad_map` when present and valid. Legacy-named
  part pad-map commands accept `pad:gate:pin` compatibility input, require a
  `Part.default_pin_pad_map`, and update the referenced first-class
  `pool/pin_pad_maps` record; they do not write `Part.pad_map`. Runtime uses
  `Part.pad_map` only as fallback when the first-class map is absent or
  unusable.

### 6.2 `schematic/schematic.json`

Purpose:
- schematic root metadata
- file references to sheets and definitions
- sheet-instance list
- variant selections
- checking waivers

Schema:

```json
{
  "schema_version": 1,
  "uuid": "schematic-uuid",
  "sheets": {
    "sheet-uuid-1": "sheets/sheet-uuid-1.json",
    "sheet-uuid-2": "sheets/sheet-uuid-2.json"
  },
  "definitions": {
    "def-uuid-1": "definitions/def-uuid-1.json"
  },
  "instances": [
    {
      "uuid": "instance-uuid",
      "definition": "def-uuid-1",
      "parent_sheet": null,
      "position": { "x": 0, "y": 0 },
      "name": "Main Sheet"
    }
  ],
  "variants": {
    "variant-uuid": {
      "name": "Standard",
      "fitted_components": {}
    }
  },
  "waivers": []
}
```

Rules:
- `sheets` maps sheet UUID to relative file path
- `definitions` maps sheet-definition UUID to relative file path
- `instances` is authored hierarchy, not derived data
- `variants` persists only the data-model surface defined in `ENGINE_SPEC.md`
- `waivers` use the canonical waiver model from
  `specs/CHECKING_ARCHITECTURE_SPEC.md`

### 6.3 `schematic/sheets/<uuid>.json`

Purpose:
- one authored sheet and all authored objects directly placed on that sheet

Schema example:

```json
{
  "schema_version": 1,
  "uuid": "sheet-uuid",
  "name": "Power Supply",
  "frame": null,
  "symbols": {},
  "wires": {},
  "junctions": {},
  "labels": {},
  "buses": {},
  "bus_entries": {},
  "net_declarations": {},
  "ports": {},
  "noconnects": {},
  "texts": {},
  "drawings": {}
}
```

Rules:
- all sheet-local authored objects persist here
- object maps are keyed by object UUID
- no derived connectivity data is stored in the sheet file

### 6.4 `schematic/definitions/<uuid>.json`

Purpose:
- persisted `SheetDefinition` object

Minimum schema:

```json
{
  "schema_version": 1,
  "uuid": "definition-uuid",
  "root_sheet": "sheet-uuid",
  "name": "Power Subsystem"
}
```

### 6.5 `board/board.json`

Purpose:
- complete authored board state

The board persists as one file in schema version 1.

Schema example:

```json
{
  "schema_version": 1,
  "uuid": "board-uuid",
  "name": "My Board",
  "stackup": {
    "layers": [
      { "id": 1, "name": "Top", "layer_type": "Copper", "thickness_nm": 35000, "copper_weight_oz": 1.0, "roughness_um": 0.4, "material_name": "RA Copper" },
      { "id": 2, "name": "Dielectric", "layer_type": "Dielectric", "thickness_nm": 1600000, "dielectric_constant": 4.2, "loss_tangent": 0.018, "material_name": "FR-4" },
      { "id": 3, "name": "Bottom", "layer_type": "Copper", "thickness_nm": 35000, "copper_weight_oz": 1.0, "roughness_um": 0.4, "material_name": "RA Copper" }
    ]
  },
  "outline": {
    "vertices": [
      { "x": 0, "y": 0 },
      { "x": 53800000, "y": 0 },
      { "x": 53800000, "y": 37500000 },
      { "x": 0, "y": 37500000 }
    ],
    "closed": true
  },
  "packages": {},
  "tracks": {},
  "vias": {},
  "zones": {},
  "nets": {},
  "net_classes": {},
  "keepouts": [],
  "dimensions": [],
  "texts": []
}
```

Rules:
- board authored state is monolithic in version 1
- board connectivity, fills, and DRC findings are not canonical board content
- board net entries may include optional `controlled_impedance` metadata with
  `target_ohms`, `tolerance_pct`, and `controlled_dielectric`; the dielectric
  reference is the current `StackupLayer.id`, and historical net entries
  without this object deserialize with no impedance target
- a future split requires an explicit schema version bump

#### PM057 optional graphics in profile 4

`graphics` is an optional UUID-keyed map of independent nonconductive authored
BoardGraphic objects. Its absence differs from present `{}`. Each object stores
`uuid`, declared documentation `layer`, integer-nm `width`, exact tagged `geometry`
and optional `import_key`. Geometry variants are Line, open Polyline, three-point
Arc, Rectangle, integer-radius Circle, and Polygon with outer/hole rings and
explicit filled style. Only uniquely declared Silkscreen/Mechanical layers qualify;
source geometry validation reuses certified engine predicates. BoardText and
BoardOutline remain separate. Graphic IDs cannot collide with other board sources.

Canonical Create/Set/Delete use the existing native annotation facade and journal.
Create records prior map presence; its inverse removes the map only if introduced.
Set/Delete retain presence and capture exact JSON preimages. Undo/redo and reopen
reuse recorded IDs and source values. Noncanonical or stale raw board bytes refuse
before staging; explicit profile adoption remains a separate transaction. This
source unit is now consumed by native scene projection and source-qualified object
selection: actual UUIDs, recorded arc anchors and filled geometry remain independent
of display sampling. Filled pointer hits retain hole contours. KiCad graphic
adoption now records stable source UUID-qualified ImportMap bindings alongside
native geometry. Replacement captures the prior sidecar; source refresh requires
the recorded imported geometry preimage and refuses to overwrite native edits.
Missing external sources retain native objects and bindings. Graphic-bearing
compensation uses actual source revisions, restoring board and map bytes through
reopened history. Profile-aware native validation recognizes BoardRoot 1–4.
Silkscreen/Mechanical manufacturing now consumes all six recorded shapes, including
filled holes, through exact FS46 primitives and source-qualified refusal. Exact
subset readback and artifact preview retain circle holes, polygon rings and arc
centres; successful output cannot silently omit a recorded selected-layer graphic.
Rational-centre CAM/T04 and complete C04–C06 acceptance remain required under PM057;
missing output/refusal cannot pass a required graphics positive.

#### PM057 journal-owned per-placement Pad bindings

Profile 4 component materialization can retain `source_binding` beside each
`component_pads[placedPackageUuid]` Pad. `uuid` is its freshly allocated placed
ObjectId; the library Pad is a separately pinned reference. The binding records
project/Board/placement, materialization basis, Part, Package, explicitly selected
Footprint or legacy Package, Padstack, frozen local geometry and optional explicit
ComponentInstance/PinPadMap relationships. Producer pins include actual shard,
owner/record hashes, object revision and journal incarnation; display fields are
not correspondence authority.

Create/set-package journal payloads carry complete target producer pins, explicit
old-ID/target-pin correspondences, additions, retirements and legacy-reference
registration recovery. Whole-source admission checks every source Pad exactly
once and refuses partial/foreign/stale transitions. Continuity requires surviving
recorded source history; deletion/rebirth cannot reuse a placed ID. Replacement
allocates fresh IDs. Separate profile adoption remains forward-only. Subsequent
materialization inverses retain the actual complete JSON payload and its existing
map presence. PM057 D2-H1 distinguishes immutable recorded snapshots from new
same-binding compensating transactions: restore exact semantic IDs, geometry,
map presence, Part, mapping and library pins; rebase only the decision's explicit
necessary local revision metadata onto monotonic current epochs. Preserve recorded
library hashes/incarnations/history anchors and `materialized_against`; unrelated
shards and nonversioned fields remain exact. The actual compensation and its
inverse are recorded for deterministic redo/replay/reopen. No format/schema change
or historical journal rewrite is implied; implementation proof remains pending.
Unsupported noncanonical source writes refuse before staging. Queries never mint
or adopt, and old unbound/imported canonical Pad sources retain their own rules.

Move/quarter-turn/flip project frozen local geometry through the placement pose;
flip does not rewrite the binding. Set Part retains it and reports stale state.
Physical and electrical projection reuse the source-owned occurrence index and
PM053 complete pin/map/ComponentInstance certificate. Missing geometry or binding
cannot qualify partial complete Run/Net membership. Exact integer quarter-turn
geometry is supported; other local-point rotations currently disclose unavailable
authority, with no rounding or acceptance waiver. C04/C05/C06 remain required.

#### PM061 optional process authority in profile 4

`process_source_capability` declares versioned front/back copper and optional
mask/paste layer associations validated against physical stackup sequence and
typed roles. Explicit adoption requires an independently adopted profile-4
BoardRoot and actual byte preimage; historical absence remains absence.
ProjectRoot optionally stores UUID-keyed `process_profiles`; Footprint
`process_basis` selects inline, existing IPC basis or a project profile pinned
by UUID, revision and value hash. The legacy `process_aperture_policy` string
remains descriptive and unchanged.

Optional binding `process_snapshot` preserves effective geometry, membership,
raw policy presence, source/profile/stackup pins, resolver version and transform
basis. Reads project frozen authority without rematerializing. Current inspection
reports stale inputs, proposed current results and exact differences.
Process-changing updates require reviewed proposals with complete
correspondence/allocation/retirement accounting. History preserves recorded
payloads and refuses incompatible dependencies.

### 6.6 `rules/rules.json`

Purpose:
- persisted rule set for board and checking consumers

Schema:

```json
{
  "schema_version": 1,
  "rules": [
    {
      "uuid": "rule-uuid",
      "name": "Default Clearance",
      "scope": "All",
      "priority": 1,
      "enabled": true,
      "rule_type": "ClearanceCopper",
      "parameters": { "Clearance": { "min": 100000 } }
    }
  ]
}
```

Rules:
- rule encoding must align with `ENGINE_SPEC.md`
- unsupported-but-parseable scope nodes may be persisted if they are valid IR

### 6.7 `settings/checking.json`

Purpose:
- checking severity overrides
- future checking configuration

Minimum owned content:
- ERC severity overrides
- DRC severity overrides if needed later

The exact shape may expand, but it must not duplicate authored waivers.

### 6.8 `settings/output.json`

Purpose:
- output/export presets for manufacturing and reporting

This file is optional in version 1.

### 6.9 `.ids/<filename>.ids.json`

Purpose:
- persist imported-object identity bridges for converted/import-derived projects

Rules:
- format must align with `IMPORT_SPEC.md`
- this directory is optional for purely native projects
- if present after conversion, it preserves source-origin identity metadata

### 6.10 `pool/models/` (Pool Model Files)

Purpose:
- persist behavioural-model files referenced from
  `Part.behavioural_models` (per `ENGINE_SPEC.md` § 1.1a `ModelAttachment`
  and § 1.2 `Part`)

Layout:
- one file per model, content-addressed by SHA-256 of the file bytes
- subdirectories partition by `ModelRole` (`ibis/`, `spice/`,
  `touchstone/`, `ami/`, `thermal/`, `verilog_a/`, `vhdl_ams/`)
- IBIS-AMI model bundles are stored as a directory
  (`ami/<sha256>/`) containing the `.ami` file plus per-platform
  binary cosimulation libraries; the directory's content sha256 is
  the bundle's identifier

File contents:
- raw vendor file bytes; Datum never rewrites or normalises model
  payloads
- encrypted vendor blocks pass through verbatim — Datum does not
  decrypt and does not re-encrypt

Current validation/query surface:
- `datum-eda project query <root> pool-models` enumerates regular
  `pool/models/<role>/<sha256>.<ext>` blobs, recomputes file SHA-256,
  reports whether the filename hash matches file bytes, derives the
  deterministic model UUID, and reports part attachment references discovered
  from `Part.behavioural_models`, including explicit `referenced` / `orphaned`
  lifecycle flags for retained blobs
- `datum-eda project validate <root>` reports missing provenance-backed model
  blobs, filename/hash mismatches, and `Part.behavioural_models` model UUIDs
  that no longer match the deterministic UUID derived from the referenced
  content hash
- `datum-eda project gc-pool-models <root>` is dry-run by default and removes
  orphaned regular model blob files only when `--apply` is supplied; hash
  mismatches, non-regular files, referenced blobs, and AMI bundle roles are
  preserved
- AMI bundle hashing, richer garbage-collection policy, and migration behavior
  remain additive target work (spec-ahead-of-code as of 2026-06-22: the
  `pool-models` / `validate` / `gc-pool-models` surfaces above ship, but the
  AMI-bundle and migration portions of this section are not implemented)

Rules:
- the model UUID is the deterministic UUID v5 over the SHA-256 hex
  string under a fixed namespace; same file at any pool path resolves
  to the same UUID
- the `models` and `part_model_attachments` index tables (per
  `docs/POOL_ARCHITECTURE.md` § 2) are derived from the file tree and
  are always rebuildable
- this directory is optional for projects that do not use behavioural
  attachments
- the schema is purely additive to the existing native format;
  existing projects without `pool/models/` continue to deserialize

---

## 7. Serialization Contract

All native files follow the deterministic serialization contract from
`docs/CANONICAL_IR.md`.

Required:
- map keys sorted alphabetically
- UUIDs in lowercase hyphenated form
- coordinates in integer nanometers
- angles in integer tenths of degree
- arrays ordered semantically or by UUID where unordered
- UTF-8 encoding, no BOM
- no random or non-deterministic object content

Guarantee:
- same authored data produces byte-identical file content on every save,
  every platform, every run

This guarantee is for canonical authored JSON and exchange records. Physical
SQLite allocation/WAL/backup bytes can differ while logical content and exact
payload/record digests agree. Project backup separately hashes actual copied
files and verifies retained logical content; physical database equality is not
portable asset identity.

---

## 8. Versioning and Migration

Every native file includes `"schema_version": N`.

Rules:
- the engine may read any supported version `>= 1`
- the engine always writes the current version
- migrations are explicit and version-to-version
- migration is forward-only
- an unknown future version is a load error with a clear message

> **Code status (PM054 nominal source unit):** shard/pool readers retain the
> unknown-future-version load gate. BoardRoot supports explicitly adopted
> profile 4 under PM057, feature schema 3 for
> explicit placed-pad layer connection and feature schema 2 for authored Track
> midpoint; ZoneFill supports schema 2 for successful current
> empty fill. Other native kinds still support schema 1. A BoardRoot declaring
> legacy schema 1 (or an omitted legacy declaration) cannot carry an arc midpoint;
> it refuses by source instead of loading a chord. The first canonical arc write
> explicitly adopts BoardRoot 2 in the same staged Track transaction; adoption
> is forward-only and remains after undo of the authored curve. Straight-only
> legacy source remains in its existing profile until this feature is adopted.
> All later Track writes preserve the highest adopted version, including 3.
> Curve anchors and UUID invert exactly;
> schema adoption is format metadata, not a second geometry mutation path.
> Explicit placed-pad `layer_connection` encodes Unknown (omitted legacy),
> Separate, PlatedThrough, or PlatedSpan with actual layer endpoints. Aperture
> layers and drill alone cannot supply that process fact. The first canonical
> known connection write adopts BoardRoot 3; undo restores the exact source
> fact while retaining format adoption. Undeclared connection source refuses;
> profiles above 4 remain unknown. KiCad import retains the actual parsed pad kind as
> the process fact, rather than inferring plating from a drill.
> This implements only these bounded feature transitions. General migration
> machinery and the `material_db` example below remain spec-ahead-of-code.

PM057 profile-4 adoption is a separately explicit native-write transaction:
`AdoptBoardSourceProfile` targets the authoritative BoardRoot and carries the exact
UTF-8 original byte preimage in journal history. Model/object revision guards and
an under-lease source hash/byte check refuse stale or foreign preimages before
staging. The batch contains one adoption plus guards, with no design edits.
Adoption changes only the profile declaration through the deterministic canonical
writer; legacy formatting remains historical evidence. It has no backward inverse.
Build, read, reopen and selection cannot trigger adoption. Graphics inverse proofs
start from the adopted canonical preimage, including absent versus empty maps.
Profile 4 is the declared boundary for PM057 graphics and placed-Pad bindings;
this adoption unit alone does not deliver their operations, native selection or
manufacturing consumers. Those remaining mechanisms require their own focused
source/undo/replay/reopen proof and retain C04–C06 and CAM/T04 obligations.

General migration implementation requirements (target — bounded PM054 feature
adoption does not supply general migration machinery):
- one explicit migration function per version transition
- golden tests for each supported historical version

Stackup material fields are optional per layer in schema version 1. Historical
board files that only contain `id`, `name`, `layer_type`, and `thickness_nm`
deserialize with unset material metadata; no migration is required for this
additive shape.

Example (illustrative target shape; `material_db` and the 1→2 transition
are not implemented — only schema version `1` exists in code today):

```text
Version 1: stackup.layers only
Version 2: stackup.layers + material_db

Migration 1→2: add material_db = null
```

---

## 9. Imported Project Persistence

### 9.1 Before `M4`

Imported projects persist through:
1. source files (`.kicad_pcb`, `.kicad_sch`, `.brd`, `.sch`)
2. `.ids.json` sidecar identity files
3. in-memory canonical IR loaded from source on open

### 9.2 After `M4`

Imported projects may optionally be converted to native format.

Conversion rules:
- conversion creates a native project directory
- original source files are not modified or deleted
- source-origin identity metadata is preserved via imported identity state
- native persistence after conversion becomes authoritative for subsequent
  native editing

Conversion itself is not the same as source-format write-back.

---

## 10. Concurrency Model

The following Version-1 assumptions are historical format scope, not a waiver
of current canonical project leases or the new library store transaction contract.
Version 1 assumes single-writer access to a project directory.

Version 1 does not require:
- file locking
- collaborative live editing
- concurrent-write detection beyond normal filesystem behavior

Recommended workflow for multiple users:
- use version control branching
- merge at the file level

Atomic save expectations:
- a save should not leave partially written JSON files on normal success
- crash safety may use temp-file plus rename semantics

For core native library storage, section 9.F/L controls serialized SQL writes
and DELETE/FULL durability with verified foreign keys. Section 9.0/SL-021–024
retains the existing project lease, retained files, lock and canonical journal
adoption/recovery. The SQL library and a project need no shared commit transaction.
Section 9.G/M and V3 project-store backup apply only to the conditional retention
extension after separate selection. No network-WAL or cross-SQL/files atomicity
is assumed. Library SQL backups use coherent SQLite snapshots; core projects
retain coherent native-file backups. Raw live-file copies/file merges are not
substitutes for the appropriate backup or contribution protocol.

---

## 11. Acceptance Criteria

This specification is satisfied for `M4` when:
- every required file in the native project tree has a defined schema
- ownership of authored versus derived data is explicit
- save → load → save is byte-stable for unchanged native projects
- schema versioning is implemented and tested
- imported-project conversion preserves identity metadata correctly
- `specs/PROGRAM_SPEC.md` `M4` exit criteria reference this spec as the native
  format contract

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


### Ratified scalar declaration source extension — PM053 / a67z

A sheet may contain `net_declarations`, a UUID-keyed map of closed records
`{ "uuid": "<source UUID>", "name": "<scalar name>" }`. Absent collection in old
sheets means empty, never a request for inferred adoption. Declaration source UUID
and canonical NetId are distinct; identity shards retain the existing versioned
Net record and recorded occurrence anchor. A new `net_declarations` occurrence is
a real nongraphical scalar source, with no position or invented label/wire.

BusEntry adds optional `member_declaration` using the existing qualified occurrence
shape `{ "class": "net_declarations", "source_id": "<declaration UUID>",
"instance_path": [] }`. Absent/null retains existing unbound-entry semantics.
This bounded authoring slice admits a unique root-sheet context; malformed, stale,
wrong-class/sheet/context, nonmember and conflicting member-wire references refuse.
The entry's existing wire/contact plus this source reference persist the explicit
binding. Declaration names never implicitly union with local labels. PM053's new
collision/lifetime/detach rules and canonical final-state identity planning govern.

`CreateSchematicNetDeclaration` records sheet/source UUIDs and the closed source
payload. Its exact history inverse `DeleteSchematicNetDeclaration` also records
`restore_collection_absence` to restore an originally absent optional map; normal
writes cannot invoke declaration deletion. Canonical operations persist entry
bindings alongside their identity operations. Old absent fields remain
compatible; unknown unsupported versions and malformed new records refuse, without
load-time repair or allocation. Creation never silently adopts unrelated legacy
groups. No declaration rename/delete UI or unvalidated backend deletion is added.
Implementation and normal-workflow qualification are tracked by a67z; this source
contract alone is not a completed-feature or full-format acceptance claim.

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


### Current E1 source schema (partial implementation under PM053)

`.datum/electrical_identities/<id>.json` has closed fields `schema_version: 1`
and `record: { id, object_revision, identity }`. Identity is a closed tagged
Net, Bus, NetRelationship or BusInterface value. Missing directory means no
adopted authority, not an empty proved connectivity result. Unknown versions,
unknown fields, nil/path-mismatched IDs and collisions refuse. This optional
source partition is resolved into the existing DesignModel; it owns no renderer
or competing connectivity system. Old board/schematic UUIDs are not rewritten.

Net source records retain anchor occurrence, `anchor_reason` (Authored,
UnclaimedFinalGroup, SurvivingAnchor or DeletedAnchorFallback), retirement and predecessor
provenance. Complete membership and graph partitions remain derived inputs. Bus
records retain name, scalar Net IDs, occurrence-qualified representation ownership
and retirement. Net relationships retain logical/board references, explicit
Implemented/BoardOnly/SchematicOnly/Pending/Mismatch intent and revision-bound
ComponentInstance/PinPadMap/placed-terminal evidence. The optional `library_pad`
reference explicitly names the PinPadMap cell; optional `library_pin` adopts an
explicit legacy terminal/library-pin pair in the same source relationship. Neither
is recovered from names.
Bus interfaces retain same-declaration full identity or distinct related subjects
and explicit scalar mappings. Canonical Create/Set/DeleteElectricalIdentity
operations stage source bytes and exact inverses; normal semantic deletion keeps
retirement records, whereas undo/redo restores recorded history. No read allocates
identity. Source/history and Bus distribution proof do not certify graph membership.

Placed SymbolPin adds optional `library_pin` UUID, omitted when absent. New native
placements use distinct authored pin UUIDs and preserve the reusable pin reference.
Import/old-project pins keep existing UUIDs and absent provenance; no load-time
repair. `build_adopt_pin_correspondence` adopts proved references in canonical relationship
source without changing placed IDs or representation bytes. Missing/ambiguous provenance stays unverified. An Implemented
relation needs the exact map cell, source terminal library reference/gate and
ComponentInstance placement ownership before binding certification; this does not
establish complete Global Net membership. No general migration or E1 completion
is asserted by installing this schema.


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


## Shared library asset specification target

[PM066](../docs/decisions/PRODUCT_MECHANICS_066_SHARED_ENGINEERING_LIBRARY.md) and
[SHARED_LIBRARY_ASSET_SPEC](SHARED_LIBRARY_ASSET_SPEC.md), SL-010–024 and SL-050–062,
extend the native target. They fix the common record shapes, SHA-256-qualified
portable refs, V1 canonical metadata/exact payload byte profile, immutable exchange
paths and manifest-v2/library-lock adoption barrier. Existing native v1 pool
shards remain current compatibility/materialization; merely opening/saving them
must not opt into the new profile. `object_revision` remains a technical guard,
not portable revision identity. Pool priority cannot override a pinned ref.
Writers require version refusal, dependency closure, atomic lock/materialization,
recovery, Undo/Redo and unknown-field preservation proof before support claims.
This target does not authorize migration or reclassify historical native evidence.

### Persistent SQL library target — project manifest V3

**Conditional extension, not a core delivery prerequisite.** Owner-approved
PM066/SL-065–068 rollout (task `dat-library-core-rollout-xj3h`) uses existing project
formats, library lock and retained immutable files for the core library store.
Section 9.0 is the normative SQL-to-current-project bridge; full current-library
migration does not require project SQLite, V3 or simultaneous project revisions.
The following earlier reviewed V3 design is retained as a candidate if the relevant
extension is independently justified/selected; selecting a subset requires its
final format and interfaces to be reconciled before implementation.

Earlier PM066 correction, task `dat-library-database-architecture-study-t9fj`:
SHARED_LIBRARY_ASSET_SPEC section 9 defines the candidate project-store profile. Project manifest schema
version 3 adds required `library_store` with path `library/library.sqlite`, stable
store UUID, store schema version 1, profile `datum-library-json-v2` and binding
schema version 2. Its exact closed record is section 9.A4; ComponentInstance shard
schema V2 and journal operation/locator contracts are section 9.M. These numbers
are independent of existing BoardRoot profiles 1–4.

The SQL store retains adopted exact revisions/content/receipts and the model
resolves them through exact occurrence contexts. Active design adoption is
committed only by the canonical project journal; prepared SQL rows are inert.
Section 9.G/L defines pre-retention, durable publication, crash outcomes, undo,
backup and restore. Portable raw payloads remain unchanged; native local-object
projection is explicit and reversible, including coexisting revisions.

V3 format adoption is separate, explicit and forward-only. Opening a legacy
project does not migrate it; an accepted empty V3 baseline does not claim its
legacy assets are migrated. Existing IDs, physical/process snapshots and historical
operation meanings remain protected. Unsupported readers/capabilities refuse
before writes/partial output. Same-change implementation proof must establish the
actual readers, writer/recovery and interoperability before enabling the target;
this specification amendment itself supplies no runtime support.

Format-only adoption of an already managed V2 project retains its exact legacy
library_lock declaration/content and read-only provider under section 9.A6. It
does not invalidate users because the new SQL store starts empty. Context migration
is a later explicit adoption with a validated V2 Part/physical-choice representation;
untouched occurrences and undo/history keep their original provider. Section 9.M
defines exact per-object active SourceLocatorV2/SourceChangeV2 ownership cutover,
retained legacy preimages and inverse. Pool enumeration cannot register the same
local ObjectId from both JSON and SQL or silently select by priority. Distinct
local definition IDs are used when old users still need the legacy source, while
portable asset and placed component/pad/wire identities remain intact.
