# Gerber X2 layer functions — Datum conformance note

Source held: `source/Gerber-Layer-Format-Specification-rev-2021-11.txt`
(314,044 B, full text extracted from the Ucamco PDF; SHA-256 in
`source/SHA256SUMS`). Revision **2021-11**. Obtained 2026-11-24 at owner
instruction.

**Why this document matters more than its subject suggests.** Datum already
writes this format — `crates/engine/src/export/` holds `copper.rs`, `mask.rs`,
`silkscreen.rs`, `outline.rs`, `excellon.rs`, `gerber_mechanical.rs` — and it
currently emits **no X2 attributes at all** (a grep for `%TF` and `TF.` across
`export/*.rs` returns nothing). This specification therefore supplies both the
missing output vocabulary and the remap target for Datum's internal layer
identity, which is presently inherited from KiCad.

**Licensing posture — UNRESOLVED, owner decision.** Ucamco publishes this
specification at no charge for implementation, which is a materially different
posture from the IPC and IEC texts in this folder. **Its licence terms have NOT
been read** and no redistribution right is claimed. The text is in gitignored
`source/`; the vocabulary below is recorded as implementation reference. Any
change to that posture is a PM029-class decision.

## `.FileFunction` — the attribute

Set with the `TF` command and **must be defined in the file header**. §5.6.3
(`.FileFunction`) identifies a file's function in the PCB layer structure. The
specification states that for production the bare minimum is to set
`.FileFunction` and `.FilePolarity`.

Example form: `%TF.FileFunction,Soldermask,Top*%`

## `.FileFunction` value vocabulary, revision 2021-11

| value | notes |
|---|---|
| `Copper,L<p>,(Top\|Inr\|Bot)[,<type>]` | `p` > 0, consecutive; top is always `L1`. `<type>` ∈ `Plane`, `Signal`, `Mixed`, `Hatched`. "The top side is the one with the through-hole components, if any." |
| `Plated,i,j,(PTH\|Blind\|Buried)[,<label>]` | drill/rout span, copper layer i→j; order not significant. `<label>` ∈ `Drill`, `Rout`, `Mixed` |
| `NonPlated,i,j,(NPTH\|Blind\|Buried)[,<label>]` | as above |
| `Profile,(P\|NP)` | board outline and **only** the outline. **Mandatory in a PCB fabrication data set.** `P`/`NP` = edge-plated or not |
| `Soldermask,(Top\|Bot)[,<index>]` | usually negative polarity (the image is the openings). `<index>` numbers multiple masks per side from the copper outwards, starting at 1 |
| `Legend,(Top\|Bot)[,<index>]` | **"A.k.a. 'silk' or 'silkscreen'."** Printed on top of the solder mask |
| `Component,L<p>,(Top\|Bot)` | component information; `p` is the copper layer the components attach to |
| `Paste,(Top\|Bot)` | "Locations where solder paste must be applied." |
| `Glue,(Top\|Bot)` | **"Glue spots to fix components prior to soldering."** Renamed from `Gluemask` — see the specification's revision history |
| `Carbonmask`, `Goldmask`, `Heatsinkmask`, `Peelablemask`, `Tinmask` `,(Top\|Bot)[,<index>]` | `<index>` as for `Soldermask` |
| `Depthrout,(Top\|Bot)` | |
| `Viafill` | |
| `Pads,(Top\|Bot)` | |
| `Drillmap`, `FabricationDrawing`, `Vcutmap`, `ArrayDrawing` | documentation outputs |
| `AssemblyDrawing,(Top\|Bot)` | |
| `Other` | |

## Mapping Datum's `FootprintDrawingLayer` onto it

`crates/engine/src/pool/footprint_drawing.rs:8` defines ten variants. Mapped
against the vocabulary above:

| Datum variant | `.FileFunction` | disposition |
|---|---|---|
| `FrontSilkscreen` / `BackSilkscreen` | `Legend,(Top\|Bot)` | genuine output layer |
| `FrontFabrication` / `BackFabrication` | `AssemblyDrawing,(Top\|Bot)` / `FabricationDrawing` | genuine output layer |
| `FrontAdhesive` / `BackAdhesive` | `Glue,(Top\|Bot)` | **not a layer.** The specification's word is "glue SPOTS" — discrete located deposits, so this is a typed process feature. See DBV2-R31 / DBV2-R32 |
| `FrontCourtyard` / `BackCourtyard` | **none** | not a fabrication output. Corroborates courtyard as a typed field (`Footprint.courtyard: Polygon` already exists, duplicating the layer variants) |
| `UserDrawings` / `UserComments` | **none** | internal documentation, correctly not an output |

**Six of ten variants resolve directly; the two with no function are exactly the
two independently identified as belonging in typed fields or as internal
documentation.** Two independent lines of evidence reaching the same split.

**Datum deviations, recorded as deliberate rather than drift:**

1. Datum emits **no** `.FileFunction` attributes today. Every exported artifact
   is therefore unidentified to the fab beyond its filename. Tracked:
   `dat-layer-identity-remap-qha1.4`.
2. Datum's `LayerId` is `pub type LayerId = i32` (`ir/geometry.rs:108`) carrying
   **KiCad's** layer numbering, and `gui-protocol/src/lib.rs:2443-2462` maps those
   integers back to KiCad name strings. This vocabulary is the ratification target
   that replaces it. Tracked: `dat-layer-identity-remap-qha1`.
3. `Profile,(P|NP)` is **mandatory in a fabrication data set**. Whether Datum's
   `export/outline.rs` satisfies that is **NOT VERIFIED** — no claim either way.

## Sections cited by Datum requirements

Per this folder's rule that a standard is adopted only when something cites a
section, not a designation:

| requirement | cites |
|---|---|
| **DBV2-R29** | `.FileFunction` value vocabulary (§5.6.3) as the remap target for inherited layer identity |
| **DBV2-R31** | `Glue,(Top\|Bot)` — "glue spots", establishing adhesive as a deposit rather than a drawing layer |
| **DBV2-R32** | the same, for the export mapping of a deposit record |
