# IPC-2221 solder-mask design — Datum conformance note

**Provenance: KNOWLEDGE EXTRACTION, no source text held.** No IPC-2221 document
is in `source/`. IPC sells this standard; acquiring and retaining its text is a
PM029-class rights question that has not been decided. At owner instruction
(2026-12-01) this note records the **factual framework** of IPC-2221's
solder-mask design provisions from established public knowledge and maps it onto
Datum's mask surfaces. Treat it as **REFERENCE**, not a licensed adoption and
not a source-backed extraction. Every numeric value is flagged as unverified
against a held source — which, for an extract-only note, is its entire numeric
content.

**Scope: IPC-2221's solder-mask provisions only.** IPC-2221 is the generic
printed-board design standard and covers much more (conductor spacing, holes,
current/thermal). This note extracts the **solder mask (solder resist)** design
rules. Other IPC-2221 domains, if needed, extend this note or get a sibling
`IPC_2221_<topic>.md`; this keeps one note per standard.

Revision scope: **not pinned.** IPC-2221 exists in multiple revisions
(IPC-2221, IPC-2221A, IPC-2221B). No source is held, so no revision is claimed.

## What IPC-2221 defines for solder mask

IPC-2221 defines how the solder-mask (solder-resist) layer is laid out over the
copper so the mask protects the surface, defines where solder wets, and remains
manufacturable at the fabricator's registration capability. Its load-bearing
design concepts:

- **Mask clearance (expansion).** The mask opening is enlarged relative to the
  copper feature it exposes, so that mask-to-copper misregistration does not
  encroach on the solderable area. The required clearance is driven by the
  fabricator's **mask-to-copper registration tolerance**.
- **Pad definition type.** Which edge defines the solderable area:
  - **Non-solder-mask-defined (NSMD)** — opening larger than the copper pad; the
    copper edge defines the pad.
  - **Solder-mask-defined (SMD)** — opening smaller than the copper pad; the
    mask overlaps the copper perimeter and the mask edge defines the pad.
- **Mask web / dam.** The strip of mask retained between two adjacent openings
  has a minimum manufacturable width; below it the dam cannot be reliably formed
  and adjacent openings merge.
- **Via protection.** A via's copper may be left **exposed** (open), **tented**
  (covered by mask), plugged or filled, per design intent and fabricator
  capability.

**Numeric values** — clearance magnitudes and minimum web/dam widths are
fabricator-capability dependent; this note asserts none without a held source.

## How Datum represents it — mapping onto `padstack.rs` / `footprint.rs`

Datum carries solder mask as a per-padstack policy plus optional explicit
geometry, with standalone openings available on a footprint.

| Datum surface | IPC-2221 mask concept |
|---|---|
| `PadstackMaskPolicy::ExpansionNm(i64)` (`padstack.rs:183`) | mask clearance/expansion over the pad; a positive value opens wider than copper (NSMD direction), a negative value opens narrower (SMD direction) |
| `PadstackMaskPolicy::Exposed` (`padstack.rs:181`) | copper left open in the mask |
| `PadstackMaskPolicy::Tented` (`padstack.rs:182`) | copper covered by mask (via tenting) |
| `PadstackMaskPolicy::Inherit` (`padstack.rs:180`, default) | take the governing rule/default rather than a per-pad value |
| `Padstack.mask_geometry: Option<PadstackMaskGeometry>` → `OffsetRectangle` (`padstack.rs:9-11`, `24`) | explicit mask-opening shape override instead of a derived expansion |
| `Footprint.mask_openings: Vec<ProcessOpening>` (`footprint.rs:90`, `63-69`) | standalone mask openings placed per face (`StencilFace`), with their own center/rotation/aperture |

## Datum deviations, recorded as deliberate rather than drift

1. **Clearance is a supplied value, not a derived one.** `ExpansionNm` is a
   caller/rule input. Datum does not compute it from a mask-to-copper
   registration-tolerance model, so a Datum mask clearance encodes intent, not a
   derived manufacturability margin.
2. **No explicit SMD / NSMD pad-type field.** The distinction is representable —
   a negative `ExpansionNm` or an `OffsetRectangle` narrower than the pad is
   SMD; a positive expansion is NSMD — but Datum stores no named pad-definition
   type. The type is inferred from geometry, not declared.
3. **No web/dam minimum check.** Nothing in the footprint path validates the
   retained mask width between adjacent openings against a manufacturable
   minimum. A diagnostic for it is target work.
4. **`OffsetRectangle` is the only explicit mask geometry.** Non-rectangular
   mask overrides are not representable as explicit geometry today; they fall
   back to the expansion policy.

## Sections cited by Datum requirements

**Nothing is ADOPTED.** No source is held and no requirement derives on an
IPC-2221 section. Current relationships are to Datum's implementation:

| consumer | relationship |
|---|---|
| `crates/engine/src/pool/padstack.rs` | owns `PadstackMaskPolicy` / `PadstackMaskGeometry` — the per-pad mask representation above |
| `crates/engine/src/pool/footprint.rs` | owns `mask_openings` — standalone per-face openings |

A requirement that comes to rest on an exact IPC-2221 **section, clearance value
or minimum web width** is the trigger to acquire the actual document under a
PM029-class rights determination and promote this note from knowledge-extraction
to source-extraction.
