# IPC-7525 stencil / solder-paste aperture design — Datum conformance note

**Provenance: KNOWLEDGE EXTRACTION, no source text held.** Same class as
`IPC_7351_LAND_PATTERNS.md`: no IPC-7525 document is in `source/`. IPC sells this
standard; acquiring and retaining its text is a PM029-class rights question that
has not been decided. At owner instruction (2026-12-01) this note records the
standard's **factual framework** from established public knowledge. Treat it as
**REFERENCE**, not a licensed adoption and not a source-backed extraction.

**Weaker anchor than the IPC-7351 note, stated plainly.** The IPC-7351 note maps
onto working engine code. **Datum implements nothing from IPC-7525 today** — the
solder-paste aperture is a caller-supplied expansion (`ipc_footprint.rs`,
`paste_policy: ExpansionNm(-paste_reduction_nm.abs())`) bound to no standard.
This note therefore describes a **framework and a gap**, not a conformance
surface. It says what Datum's paste policy *should* be governed by.

Revision scope: **not pinned.** IPC-7525 exists in multiple revisions
(IPC-7525, IPC-7525A, IPC-7525B). No source is held, so no revision is claimed.

## What IPC-7525 is

IPC-7525, *Stencil Design Guidelines*, governs the **solder-paste stencil
aperture** — the opening cut in the stencil through which paste is deposited onto
a pad. The aperture is usually **not** 1:1 with the pad; it is reduced, reshaped
or subdivided to control paste volume, prevent bridging, and guarantee clean
release from the stencil. Two load-bearing rules decide whether a given aperture
will release paste at all.

## Area ratio — the release rule

**Area ratio (AR)** = aperture opening area ÷ aperture wall (side) area. Paste
releases from the stencil cleanly only when the opening area dominates the wall
area the paste clings to.

- Rectangular aperture, length `L`, width `W`, stencil thickness `t`:
  `AR = (L · W) / ( 2 · (L + W) · t )`
- Circular aperture, diameter `D`: `AR = D / (4 · t)`

Widely-published guideline: **`AR ≥ 0.66`** for acceptable paste release. Below
it, paste preferentially sticks to the aperture walls and transfer efficiency
collapses.

## Aspect ratio — the fine-pitch rule

**Aspect ratio** = aperture width ÷ stencil thickness = `W / t`. Applied to
narrow rectangular (fine-pitch) apertures. Widely-published guideline:
**`aspect ratio ≥ 1.5`**.

Together: stencil thickness `t` is chosen for the **finest-pitch** component on
the board, then every aperture is checked against both ratios. A thick stencil
that suits large parts can fail the ratios for fine-pitch parts — the two rules
are what force that trade-off into the open.

**Confidence.** `AR ≥ 0.66` and `aspect ratio ≥ 1.5` are the canonical,
near-universally-republished IPC-7525 thresholds; the area-ratio formulae are
standard geometry. Exact rounding, per-case exceptions, and the governing
revision are **not verified against a held source** (extract-only).

## Aperture shaping and reduction (framework, not pinned values)

- **Standard components:** aperture ≈ 1:1 with the land is a common default.
- **Fine-pitch:** apertures are **reduced** relative to the copper to prevent
  bridging, and reshaped — rounded-rectangle, **home-plate** / inverted
  home-plate — to bias paste inward.
- **Large thermal pads (e.g. QFN, DFN):** a single large aperture over-pastes
  and floats the part. The paste is subdivided into a **windowpane / grid** of
  smaller apertures giving partial coverage (commonly cited around 50–80% paste
  area). Specific percentages are process-and-part dependent and are **not**
  asserted here without a held source.

## What Datum would need to honor this

Datum's IPC-7351B generator takes `paste_reduction_nm` as a caller input and
emits `paste_policy: ExpansionNm(-paste_reduction_nm.abs())`. There is **no**
stencil-thickness concept, **no** area-ratio check, and **no** aspect-ratio
check anywhere in the IPC footprint path. To bind the paste aperture to this
standard, Datum would need, at minimum:

| needed | where it would live |
|---|---|
| a stencil-thickness input (board- or process-level, not per-footprint) | a process/fabrication basis, not `IpcFootprintBasis` |
| area-ratio and aspect-ratio diagnostics on paste apertures | alongside `library_graph_diagnostics_ipc.rs` |
| thermal-pad windowpane generation | the IPC footprint generators |

Until then, **Datum's paste apertures carry no manufacturability guarantee** and
must not be described as IPC-7525-checked.

## Sections cited by Datum requirements

**Nothing is ADOPTED.** No source is held and no requirement derives on an
IPC-7525 section. The only current relationship is the explicit gap:

| consumer | relationship |
|---|---|
| `crates/engine/src/pool/ipc_footprint.rs` | sets `paste_policy` from a caller input bound to **no** standard — the gap this note names |
| `docs/IPC_FOOTPRINT_SYSTEM.md` | product direction naming paste policy as a validated surface (target work) |

A requirement that comes to rest on an exact IPC-7525 **section, ratio threshold
or thermal-coverage figure** is the trigger to acquire the actual document under
a PM029-class rights determination and promote this note from
knowledge-extraction to source-extraction.
