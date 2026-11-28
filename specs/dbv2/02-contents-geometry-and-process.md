# DBV2 — Stage one — keepouts, adhesive and layer identity

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** Keepouts as DRC-informing geometry with courtyard DERIVED (owner-defined), adhesive as a typed process feature (DBV2-R30/R31/R32), and layer identity as Datum's own (DBV2-R29).
>
> **This document GOVERNS.** Keepout and courtyard semantics, adhesive typing and its deposit geometry, and the typed layer-identity vocabulary.
>
> **This document MERELY CITES.** `SHARED_LIBRARY_ASSET_SPEC.md` §9.C C5 (`process_definition`) for the per-footprint process record. THAT CITATION BINDS NOTHING HERE — C5 is governed in that document, not this one.
>
> **Upstream.** Child 00 (R29/R30/R31/R32).
> **Downstream.** `specs/LAYER_IDENTITY_REMAP_SPEC.md` (R29 remap, itself `pending`); child 05 (padstack process fields).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §3.4–§3.6 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 487–1105 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

---

### 3.4 Keepouts are DRC-informing geometry; courtyard is DERIVED — OWNER DEFINED

**A keepout is a boundary that reports to the rules checker.** Owner's words:
*"these are warnings that a rule is sometimes broken but need to warn the system."*

- **Severity is `warning`, not `error`.** A keepout violation is advisory and
  knowingly overridable, but it **must always surface.** It never silently passes
  and it never hard-blocks.
- **Three distinct kinds, not one:** **copper-pour**, **route** (tracks and vias),
  and **placement** (other footprints). A keepout carries **which restriction kinds
  it asserts**, so the set is data.
- **A keepout is stored geometry** — it is authored, not derivable.

**Measured v1 shortfall, with its cohort and units stated** — the two figures below
count different things and are not interchangeable. v1 models only copper-pour
(`footprint.rs:80`, `pour_keepouts: Vec<CopperPourKeepout>`) and refuses every other
restriction combination.

| cohort | unit | count | how measured |
|---|---|---|---|
| **source corpus** (`/usr/share/kicad/footprints`, 15,416 files) | footprint-level **zone declarations** | **473** | regex `\(\s*zone\b` over all 15,416 files, 2026-11-25 |
| same | **files** carrying at least one | **228** | same pass |
| same | files whose restriction set v1 can represent | **2** | converter guard replay |
| **installed store** (generation 4) | payloads containing a **copper-pour keepout** | **0** | `library.sqlite` `mode=ro&immutable=1`, `content` scan |
| same | payloads containing any `keepout` token | **267** | same scan; a substring count, so an **upper bound**, not a declaration count |

**CORRECTED 2026-11-25 — the previous "1,352 source footprints carry a rule area" was
a substring artifact, and the corrected figure is 473 across 228 files.** Searching for
the substring `(zone` matches **1,352** files because it also matches **`(zone_connect`,
present in 1,138 files.** `zone_connect` is a **pad's thermal-relief policy** — a
property of one pad — not a rule area. The word-boundary count is 473 declarations in
228 files. The two constructs were conflated, and the earlier figure was also
mislabelled as installed-store evidence when it came from the source corpus.

**Each cohort now carries its own measurement**, and any acceptance condition on
keepouts names which cohort and which unit it grades. A zone *connection policy* is a
third construct, counted in its own row above and in no keepout figure. The board model already has the general form —
`Keepout { uuid, polygon, layers, kind }` — and the footprint model does not
(§4.10).

**A keepout also carries a LAYER SPAN, and that — not the restriction set — is what
blocks the measured 50.** The refusal at `keepouts.rs:15-31` keys on the **plural
`(layers …)` field name**: measured, 322 source zone nodes use `layers` and 151 use
the singular `layer`. The source spans are not simple — 32-copper-layer spans,
`*.Cu` wildcards, and mixed copper/non-copper sets (`F.Cu`+`F.Paste` 60 nodes,
`F.Cu`+`Dwgs.User` 21).

**DBV2 requires a `LayerSpan` type** carrying an explicit set, a wildcard over a
class (all copper), or a named range — not a layer list whose meaning depends on a
foreign name. **This is entangled with §3.6:** a footprint-local keepout on `In7.Cu`
is meaningless until layer identity is Datum's own, because a library asset cannot
know the board's inner-layer count. The span must be expressed in **layer
function and relative position**, not absolute board layer numbers.

**Courtyard is DERIVED, not stored.** Owner confirmed. It is computed from body
dimensions plus IPC density class, so **it cannot drift from the body it
describes**, and it costs nothing to store. v1 imports it as a polygon; DBV2
computes it.

#### The derivation needs an INPUT, and at import there is none — this is a required decision

**Measured, and it is a contradiction in this specification as first written.** A
derived courtyard needs body dimensions and a density class. The converter supplies
**neither**: `convert.rs:79` sets `Package.body_dimensions: None`, along with
`body_height_nm: None`, `ipc_basis: None` and `standards_basis: None`. For many of
the affected assets **the courtyard artwork is the only body evidence in the
source.**

So "courtyard is derived, not stored" taken alone **converts 154 refusals into
13,658+ imported footprints with no courtyard at all.** That is worse than the
refusals it removes.

**And 205 source files declare that they have NO courtyard ON PURPOSE.** Measured
2026-11-25: 205 corpus files carry `allow_missing_courtyard` in their `attr` list, and
**all 205 contain no courtyard-layer artwork whatsoever.** For those assets absence is
an authored engineering statement, not missing data. A requirement that every footprint
carry a courtyard would **overwrite 205 deliberate waivers with a fabricated
clearance** — the inverse of the defect this section was written to prevent.

**DBV2 therefore carries courtyard STATE as typed data, four values, never a bare
polygon-or-nothing:**

| state | meaning | source evidence |
|---|---|---|
| `waived` | the author declared no courtyard applies | `allow_missing_courtyard` present — 205 measured |
| `inherited` | a source courtyard contour was retained as authored geometry | courtyard-layer artwork present, not yet verified |
| `derived_verified` | computed from a body dimension and density class that are themselves verified | both inputs present and verified |
| `unresolved` | no courtyard, no waiver, no verifiable input | the honest state for the remainder |

**`unresolved` is a reportable state, not a silent null.** A designer and the DRC must
be able to tell "this asset asserts no courtyard" from "we do not know this asset's
courtyard," and an unverified derived value must never be presented as a verified
clearance. **An inferred package body and an unverified density class cannot validate
each other** — two unverified inputs do not produce a verified output.

**DBV2 therefore requires BOTH of the following for the non-waived population, and
they are not alternatives:**

1. **A stated body-dimension derivation for imported assets.** The candidate inputs
   are the `F.Fab` fabrication outline, the courtyard contour inverted by the
   density class it implies, or the package code where §6.1's 22.65% parametric
   families supply one. **Which input, and its precedence order, is specified in
   the import unit against this requirement — but a footprint with no body
   dimensions does not satisfy DBV2-R3's "full fidelity."**
2. **The source courtyard is RETAINED as authored geometry alongside the derived
   one**, flagged as inherited under §4.11's `origin` criterion, until a body
   dimension exists to derive from. Retention is the fallback that stops the
   derivation requirement from destroying data while it is being built.

**Consequence for §3.6's deletion of the courtyard layer variants:** the variants
go, because a courtyard is not a drawing layer. But an **arc-capable, hole-capable
boundary type** is required for the retained contour in (2) — measured: 218 files
carry an arc on a courtyard layer (497 `F.CrtYd` arc nodes, 83 `B.CrtYd`), and the
dominant unsupported shape is **one arc plus three straight edges** (80 files),
which the current certifier rejects because it accepts only one-arc-plus-one-edge or
the two-arc capped strip. `Polygon { vertices, closed }` cannot hold an arc.

**This is the highest-leverage single unresolved sentence in the import question**
(§8 H-12): if the derivation lands, 154 refusals vanish with guard deletions and no
new geometry type; if it does not, an arc boundary type is required. The decision is
**not** a converter decision.

**And v1 models courtyard TWICE, which is a defect DBV2 removes.**
`pool/footprint.rs:89-92` carries `courtyard: Polygon` and
`additional_courtyards: Vec<Polygon>` — a typed field — while
`FrontCourtyard` / `BackCourtyard` **also** exist as `FootprintDrawingLayer`
variants matched against the `"F.CrtYd"` / `"B.CrtYd"` string literals at
`pool/footprint_drawing.rs:224-228`, and `open_source_courtyards()`
(`footprint.rs:116-120`) reads the courtyard back out of `self.drawings` — out of
the layer representation. **The same concept is modelled once correctly as data and
once as an inherited layer name.** That is a redundant representation of one
capability, the same defect class as a redundant tool under the Lean doctrine.
DBV2 keeps the typed field and **deletes the two layer variants.**

Corroborating evidence from the output vocabulary (§3.6): `FrontCourtyard` and
`BackCourtyard` have **no Gerber X2 `.FileFunction` at all**, because a courtyard is
not a fabrication output. Two independent lines of evidence reach the same split.

### 3.5 Adhesive is a typed process feature — DBV2-R30 / R31 / R32

Adhesive leaves the layer vocabulary and becomes `process_definition` data under
governed §9.C C5. The per-footprint record carries **geometry only**:
`{ uuid, face, center, diameter_nm }`. Material and cure properties are a
process-basis selection and are **never stored per footprint**.

**`diameter_nm` is the PAINTED extent — the outer edge of the stroke, not twice the
authored radius.** A KiCad adhesive dot is an `fp_circle` whose `end` gives a radius and
whose `stroke` has width, and a filled circle paints outward to half that stroke beyond
the radius:

```
diameter_nm = 2 * radius + stroke_width
```

Measured on the specimen, `Crystal.pretty/Crystal_SMD_5032-2Pin_5.0x3.2mm.kicad_mod`:
`(center 0 0) (end 0.4 0) (stroke (width 0.1) (type solid)) (fill yes)` — radius
**0.40 mm**, stroke **0.10 mm**, so the painted deposit is **0.90 mm** across.
**Copying twice the radius yields 0.80 mm and loses 0.10 mm — 11% of the deposit.** A
dispense instruction wrong by 11% is a process defect, not a rounding difference, so the
extent is specified here rather than left to the implementer.

#### The governing standard, named — and the question it CLOSES

**`IPC-SM-817A`, "General Requirements for Dielectric Surface Mounting Adhesives"**
(Rev A 12/14, original 11/89), researched 2026-11-24 under explicit owner
authorization. Note: `docs/standards/IPC_SM_817_ADHESIVES.md`.

**The finding is negative, and its evidence is the standard's STRUCTURE, not its
text.** The register records that **no document was acquired and nothing is held in
`source/`**; what was read is the freely published **table of contents** —
*"the requirement VALUES were not read; only headings."* Those headings are complete,
and they contain **no section on deposit volume, diameter, height, location or
dispense order**, while §§3.2–3.5 and 4.5 are entirely material and test properties:
viscosity, working time, spread/slump, shear strength, cure, solvent resistance,
hydrolytic stability, dielectric strength and constant, dissipation factor.

**What that evidence can and cannot establish — narrowed 2026-11-25.** A complete
table of contents **can** establish that the standard has no geometry *section*. It
**cannot** establish everything the standard requires inside its sections, because the
values were never read. **So `{ uuid, face, center, diameter_nm }` is a PROJECT
DECISION, informed by the standard's structure and consistent with it — not a
derivation from the standard's requirements.** This specification claims the former and
not the latter. Material and cure belong to a project-level basis selection on the same
footing.

**CORRECTED — an earlier revision closed this section by calling the question
"unmeasured."** It is not unmeasured; it is **answered in the negative**, and the
schema's justification is that answer. What remains genuinely unknown is only what a
*fab* might want beyond the standard, which is a different question from what the
standard requires.

**Datum already has the home for the material half:**
`Footprint.process_basis: Option<ProcessBasisSelector>` (`pool/footprint.rs:110`).

**Acquisition is recorded as NOT RECOMMENDED**, so the absence of the source text is
a **decision**, not an evidence gap. IPC lists IPC-SM-817 as *"No Longer
Maintained"* and **gives no reason**; the causal account — SMT, reflow and paste
chemistry made the adhesive stage obsolete — is **the owner's attributed engineering
judgement and is NOT a sourced finding.** This specification does not cite it as one.

#### R31/R32 are NOT a new mechanism — the precedent is four features deep

**This matters because §8 correctly gates new mechanisms behind numbered decisions
(H-14 does that for `BoardProfileContribution`). R31 and R32 must not be gated that
way, because they add no mechanism.** `Footprint` already carries four typed process
features (`pool/footprint.rs:80-92`):

| existing field | type | line |
|---|---|---|
| `pour_keepouts` | `Vec<CopperPourKeepout>` | :80 |
| `mounting_holes` | `Vec<MountingHole>` | :82 |
| `stencil_windows` | `Vec<StencilWindow>` | :84 |
| `mask_openings` | `Vec<ProcessOpening>` | :86 |

and `ProcessOpening` (`:64`) is **structurally almost identical to the adhesive record
R32 specifies**:

```rust
pub struct ProcessOpening { uuid: Uuid, face: StencilFace, center: Point,
                            rotation: i32, aperture: PadstackAperture }
```

An adhesive deposit is `{ uuid, face, center, diameter_nm }` — the same shape with a
simpler aperture. **A typed, faced, centred process feature on a footprint is an
established pattern in this codebase, used four times.** R31 and R32 therefore need
no numbered decision; they are a fifth instance of an existing mechanism.

**The same four precedents are what make §3.4's courtyard change a DELETION rather
than a redesign.** `Footprint.courtyard: Polygon` (:89) and `additional_courtyards`
(:92) already coexist with the `FrontCourtyard`/`BackCourtyard` layer variants — one
capability represented twice, which is CLAUDE.md's redundant-tool defect in its Lean
doctrine. Removing the variants removes a duplicate, not a feature.

#### Corroboration from the output vocabulary

Gerber X2's `.FileFunction` `Glue,(Top|Bot)` is a **deposit**, not a layer, which
corroborates the typed field independently (§3.6). Note:
`docs/standards/GERBER_X2_LAYER_FUNCTIONS.md`, which also records three deliberate
Datum deviations: no `%TF` attributes are emitted at all, `LayerId` is KiCad's
numbering, and whether Datum's outline export satisfies `Profile,(P|NP)`'s
**mandatory** status in a fabrication data set is **NOT VERIFIED — no claim either
way.**

> **Dependency CLOSED 2026-11-27.** `docs/standards/` is now **tracked** — commit
> `3ffe2226`, *"track the conformance notes and withhold the source texts"* — so every
> note this specification cites there **resolves in a clean checkout**:
> `GERBER_X2_LAYER_FUNCTIONS.md`, `IEC_61360_DATA_SPEC.md`, `IPC_2578_BOM_AML.md`,
> `IPC_SM_817_ADHESIVES.md` and `README.md`, with `source/` still excluded by
> `.gitignore:92` exactly as §6.1 requires. *An earlier revision flagged these citations
> as unresolvable; that gap is closed, and `.datum/` — the design record — remains
> untracked (§3.1).*

**Measured scope — this is 0.53% of the corpus.**

| layer | node references | files |
|---|---:|---:|
| `F.Adhes` | 156 | 82 |
| **`B.Adhes`** | **0** | **0** |

82 of 15,416 files. Owning families: `Oscillator` 38, `Crystal` 21, `Inductor_SMD`
19, `Resistor_SMD` 3, `Sensor` 1. For scale, in the same scan `F.Paste` has 242,683
references and `F.Mask` 241,213 — adhesive is **three orders of magnitude** below
the process layers actually in use. **`B.Adhes` is referenced by nothing in the
entire corpus**, and bottom-side glue is the one case the process ever existed for:
a bottom-side SMD part surviving a wave-solder bath on a mixed-technology board.
The library carries a front-side adhesive layer and zero instances of the only side
that needed it.

**Datum carries it anyway, through every layer of the stack** — 26 production
references across 7 files: two of the ten `FootprintDrawingLayer` variants
(`footprint_drawing.rs:11-12`), the string match **with aliases** `"F.Adhesive"` /
`"B.Adhesive"` (`:230-234`), the unassigned-mechanical fallback (`:269-270`),
converter routing (`drawings.rs:66,79,144,437-438`), KiCad layer numbers 32/33
(`import/kicad/parser_helpers.rs:877-908`), and **the wire format itself** —
`gui-protocol/src/lib.rs:2445-2446`, `32 => "B.Adhes"`, `33 => "F.Adhes"`. Datum
maintains an alias table for a layer used by 0.53% of the corpus and carries
`BackAdhesive` plus layer number 32 through the native model and the wire format
**for a layer with zero instances anywhere.** This is §3.6's unbounded-alias-list
defect in its purest form.

**The same layer carries TWO INCOMPATIBLE meanings, and they separate perfectly by
producer.** 152 adhesive nodes, 148 `fp_circle` and 4 `fp_line`:

| producer | files | adhesive class | exceptions |
|---|---:|---|---:|
| `kicad-footprint-generator` | **56** | exactly one **filled** circle — a glue dot | **0** |
| `pcbnew` (saved from the GUI) | **26** | zero filled nodes — **outline rings only** | **0** |

**100% separation — a partition, not a tendency.** A further 21 files carry 2 to 7
adhesive nodes, which is not a glue dot by construction.

- *Legitimate:* `Crystal_SMD_5032-2Pin_5.0x3.2mm` — one filled circle, radius
  0.4 mm, centred at the origin. That is a glue dot.
- *Repurposed:* `Inductor_SMD/L_12x12mm_H6mm` — three **unfilled** concentric
  circles at the origin, radii ≈0.21 / 0.55 / 0.9 mm, each with stroke width
  0.38 mm. **A ring whose stroke is wider than its own radius is geometrically
  meaningless as a dispensed deposit.** It is an illustration of the inductor's
  winding, drawn on the adhesive layer because the author had nowhere else to put a
  body feature.

**This is the owner's thesis demonstrated inside a single layer:** a manufacturing
process layer repurposed as scratch artwork, because no schema ever existed. The
destination for that artwork is a body feature or `UserDrawings` (§3.10), not glue.

**Corroborating triage marker.** `_HandSoldering` variants appear on **25 of 82**
adhesive-bearing assets (30.5%) against **86 of 15,416** corpus-wide (0.6%) — a
**55× enrichment**, and all 25 fall in the generated glue-dot class. An asset that
is both hand-solderable and glued down is **self-contradictory as a process
description**: you do not dispense adhesive for a part a person will solder with an
iron. The template applied adhesive without reference to the process its own
variant exists for. (The producer split is *not* a marker for the *presence* of
adhesive — 0.76% of `pcbnew` files versus 0.47% of generated files, only 1.6×. The
producer predicts the **shape**, not the presence.)

**CAUTION — executing *"remove the adhesive layers"* literally destroys data in
every one of the 82, and the classification is THREE-WAY, not two.** Re-scanned
2026-11-25 with a balanced-paren node walk over all 15,416 corpus files, cross-tabbed
against the `(generator)` token, **zero exceptions**:

| class | files | producer | what the data is | correct action |
|---|---:|---|---|---|
| **filled adhesive drawing** | **56** | `kicad-footprint-generator` | a real glue dot | **PRESERVE as a typed deposit** — `{ uuid, face, center, diameter_nm }` under DBV2-R32. Remove the *layer*, keep the *geometry as data*. Flag the asset |
| **unfilled outline rings** | **25** | `pcbnew` | a body feature with nowhere to live | **PRESERVE and relayer**, flag for rework |
| **no adhesive drawing at all — four RULE AREAS referencing `F.Adhes`** | **1** | `pcbnew` | layer restrictions, not artwork | **PRESERVE or explicitly report the restrictions** (§3.4) |

**CORRECTED — an earlier revision instructed the importer to DELETE the geometry of
the 56.** That predated DBV2-R31/R32, which make a glue dot a **typed process
deposit**. Deleting it destroys the very data R32 specifies a home for. Removing the
*vocabulary* is correct for all 82; **removing the geometry is correct for none of
them.**

**CORRECTED — the second class was 26 and is actually 25 + 1.** The specimen is
`Sensor.pretty/SPEC_110-xxx_SMD-10Pin_20x20mm_P4.0mm.kicad_mod`: it contains **no
adhesive drawing whatsoever** and **four zones** whose layer span is
`"F.Cu" "F.Adhes" "F.Paste"` carrying `(keepout (tracks not_allowed))`. Here `F.Adhes`
appears only as one member of a **mixed copper/non-copper layer span** on a rule area.
A remap that drops the adhesive layer without reading layer spans silently narrows four
track-keepout restrictions on a real sensor footprint. **This is the §3.4 `LayerSpan`
requirement and the adhesive remap colliding in one asset**, and it is the acceptance
specimen for both (§9.4 cond. 18, cond. 34).

DBV2-R30 is therefore **two operations on three populations**: the vocabulary goes for
all 82; the data is preserved in all 82, as a typed deposit (56), as relayered artwork
(25), or as a layer-span restriction (1). The per-asset verdict needs somewhere to
live, which is §4.11.

**What is NOT established, and is not this specification's to assert:** whether
adhesive-and-wave remains a live process anywhere. That is a domain judgement the
corpus cannot answer. The measurement is *consistent* with the owner's reading — a
front-only layer, three orders of magnitude below the real process layers, unused
back side, a third of instances repurposed — but **consistency is not proof of a
process question**, and no standards text or web source was used to support a
process claim. Equally, whether a deposit needs a volume, dispense order, material
or cure profile is **unmeasured**: the 56 corpus instances carry only a centre and a
radius, which bounds what the SOURCE can supply, not what a fab needs.

### 3.6 Layer identity is Datum's own — DBV2-R29

**The requirement, owner-directed 2026-11-24:** *Datum's layer identity must not be
KiCad's.* Layer function is carried by **Datum's own typed vocabulary, mapped to a
published standard.* Foreign layer names and foreign layer numbers are legal **ONLY
inside import and export boundary modules.** Every load-bearing dependency on the
inherited scheme is refactored onto the new vocabulary, and the inherited strings
are **DELETED** from the native model, the GUI protocol and the renderer — not
aliased, not extended.

The governed `SHARED_LIBRARY_ASSET_SPEC.md` contains **zero KiCad layer literals**
(measured 2026-11-24), so DBV2 adds a vocabulary rather than correcting governed
text. Rollout detail in `specs/LAYER_IDENTITY_REMAP_SPEC.md`.

#### What is already inside the native model, measured

| site | what is there |
|---|---|
| `pool/footprint_drawing.rs:207-258` | hardcoded KiCad name literals — `"B.SilkS" "F.SilkS" "B.CrtYd" "F.CrtYd" "B.Adhes" "F.Adhes" "Cmts.User" "Dwgs.User" "B.Fab" "F.Fab"` — **in the native pool model, not in `import/`** |
| same site | an **alias list** accepting `"Bottom Silk"`, `"Bottom Silkscreen"`, `"Top Silkscreen"`, `"F.Adhesive"`, `"B.Adhesive"`, `"User.Comments"`, `"User.Drawings"` |
| `board/stackup.rs:49` | `StackupLayerType` has six variants and **`Mechanical` collapses five distinct layer functions** — courtyard, adhesive, fabrication, user comments, user drawings |
| `gui-protocol/src/lib.rs:2443-2462` | the **integer** identity is KiCad's too: `0 => "F.Cu"`, `31 => "B.Cu"`, `36 => "B.SilkS"`, `37 => "F.SilkS"`, `44 => "Edge.Cuts"`, `46 => "B.CrtYd"` … |

**`F.CrtYd` and `Cmts.User` are KiCad abbreviations drawn from no standards
vocabulary.** The root cause is the under-typed stackup: with `layer_type`
ambiguous, the only remaining discriminator is `StackupLayer.name`, so the engine
resolves a **typed** `FootprintDrawingLayer` to a board `LayerId` by
**case-insensitive string match against the KiCad literals above.** A typed enum on
one side, a foreign string literal on the other, and the string decides.

**The alias list is the signature of the problem, not a fix.** Someone knew the
names were foreign and patched around it rather than typing the function. An alias
list is **unbounded by construction** — every new naming convention needs another
entry and nothing tells the author which conventions exist. This is a defect in
kind, not a shortfall in coverage, and standards-compliant naming is precisely what
breaks it.

#### The remap target is ACQUIRED, and six of ten variants resolve

design record §3R recorded that a remap *"cannot be specified against an unacquired target"* and
refused to write an enumeration from memory. **That blocker is closed.** The Gerber
X2 `.FileFunction` enumeration is now read from *The Gerber Layer Format
Specification* (Ucamco, rev. 2021-11) and recorded in
`docs/standards/` — the acquisition also closes Datum's missing output vocabulary,
since Datum emits RS-274X with **no `%TF` attributes at all**.

```
Copper,L<p>,(Top|Inr|Bot)[,<type>]      <type> = Plane | Signal | Mixed | Hatched
Plated,i,j,(PTH|Blind|Buried)[,<label>] <label> = Drill | Rout | Mixed
NonPlated,i,j,(NPTH|Blind|Buried)[,<label>]
Profile,(P|NP)                          board outline; MANDATORY in a fab data set
Soldermask,(Top|Bot)[,<index>]
Legend,(Top|Bot)[,<index>]               "a.k.a. 'silk' or 'silkscreen'"
Component,L<p>,(Top|Bot)                 Paste,(Top|Bot)        Glue,(Top|Bot)
Carbonmask | Goldmask | Heatsinkmask | Peelablemask | Tinmask ,(Top|Bot)[,<index>]
Depthrout,(Top|Bot)   Viafill   Pads,(Top|Bot)
Drillmap | FabricationDrawing | Vcutmap | ArrayDrawing
AssemblyDrawing,(Top|Bot)                Other
```

| Datum `FootprintDrawingLayer` | Gerber X2 function | DBV2 disposition |
|---|---|---|
| `FrontSilkscreen` / `BackSilkscreen` | `Legend,(Top\|Bot)` | **genuine drawing layer** — plotted artwork |
| `FrontFabrication` / `BackFabrication` | `AssemblyDrawing,(Top\|Bot)` / `FabricationDrawing` | **genuine drawing layer** — assembly documentation |
| `FrontAdhesive` / `BackAdhesive` | `Glue,(Top\|Bot)` | **a deposit, not a layer** → typed field, DBV2-R31 (§3.5) |
| `FrontCourtyard` / `BackCourtyard` | **NONE** | not a fabrication output → typed field; **the layer variants are the duplicate to delete** (§3.4) |
| `UserDrawings` / `UserComments` | **NONE** | internal documentation, correctly not an output → destination for the misfiled annotation in §3.10 |

**Six of the ten variants resolve against the output vocabulary, and the two with no
Gerber function are exactly the two independently identified as belonging in typed
fields.** Two independent lines of evidence reaching the same split is the strongest
result available here.

#### The remap must make a per-layer SURVIVAL decision first

The remap was originally specified as a mapping problem — inherited vocabulary in,
standards vocabulary out. **Adhesive showed it is not.** The remap also has to
decide **which inherited layers survive at all**, and that is a product decision per
layer, not a table lookup.

**DBV2 therefore requires a per-layer survival decision, made once, for all ten
`FootprintDrawingLayer` variants, BEFORE any mapping table is written.** The table
above is that decision for the ten; the vocabulary each surviving layer maps to is
narrowed to Gerber X2 above, with IPC-2581 `LayerFunction` and ODB++ still
unexamined (§8 H-3).

#### The current-state behaviour R29 replaces: geometry is WITHHELD, and on one path silently

**This is what the remap is fixing, and it was absent from this specification.**
Verified 2026-11-25, grepped across `crates/` rather than one crate.

When a footprint drawing's layer cannot be resolved to a board layer, its geometry is
**diverted, not rendered**: `pool/footprint_drawing.rs:274` pushes the drawing's uuid
into `projection.unassigned_mechanical` and `continue`s, so the geometry never reaches
`projection.graphics`. The affected layers are the same collapse family as §4.10 —
`BackFabrication`, `FrontCourtyard`, `BackCourtyard`, `UserDrawings`,
`FrontAdhesive`, `BackAdhesive`, `UserComments`.

**`unassigned_mechanical` itself is adequately surfaced** — verified by mapping every
caller across `crates/`:

| reader / caller | behaviour |
|---|---|
| `gui-protocol/src/native_board_graphics.rs:111-116` | **ungated** notice: *"{} has {} mechanical drawings awaiting their named board layers."* |
| `gerber/layers.rs:630`, `mechanical.rs:326`, `mechanical.rs:404`, `mechanical/graphic_comparison.rs:94` | all pass `require_fabrication = true`, so `artwork.rs:37` reports **and** `:50` bails |
| `gerber/artwork.rs:60` (inside `silkscreen_artwork`, the only `false` caller) | does not report mechanical withholding — **defensible**, since `unassigned_mechanical` holds only fabrication, courtyard, user-drawing, user-comment and adhesive layers (`footprint_drawing.rs:270-277`) and never silkscreen |

So the `require_fabrication` gate is **not** the defect: every caller that plots
mechanical layers passes `true`, and the one that passes `false` plots silkscreen,
where nothing silkscreen-relevant is withheld.

#### The ACTUAL silent-withholding defect: the report is keyed on a KiCad layer NAME

**This one is an R29 consequence in the strictest sense — complying with R29 silences
an existing safety report.** Verified 2026-11-25.

A second withholding path exists alongside the first. `footprint_drawing.rs:190`
diverts an arc whose exact-arithmetic range is exceeded into
`projection.unavailable` as an `ArtworkRangeFinding` and `continue`s, so its geometry
never reaches `projection.graphics`. The finding's own message says *"…exceeds exact
arithmetic range. Display and fabrication output unavailable."* This is the same class
as the census's **102** `ArithmeticRange` refusals, so it is not hypothetical geometry.

`ArtworkRangeFinding.role` (`pool/footprint_artwork_limit.rs`) can take **exactly four
values, and every one is a KiCad name literal**: `F.CrtYd`, `B.CrtYd`, `F.Fab`,
`B.Fab`. Every other layer returns `None` — **there is no silkscreen role.**

The only thing that ever surfaces these findings is `artwork.rs:50`, and they must
first survive the filter at `artwork.rs:26-33`:

```rust
if selected_layer.is_some_and(|id| {
    !stackup.layers.iter().any(|l| {
        l.id == id
            && l.layer_type == StackupLayerType::Mechanical
            && l.name.eq_ignore_ascii_case(finding.role)   // <- a KiCad literal
    })
}) { continue; }
```

**There IS an unconditional report, so what the name comparison controls is
ESCALATION, not reporting.** `load_output_board_and_model`
(`gerber/artwork.rs:116-118`) prints every finding at load time:

```rust
for finding in projection.unavailable {
    eprintln!("Placement {id}: {}", finding.message());
}
```

No `require_fabrication` gate, no `selected_layer` filter, no stackup-name comparison.
`load_output_board` (`:88`) is a thin wrapper over it, and **every CLI load goes through
one of the two** — 31 call sites across 11 files in `crates/cli/src/` (`gerber/layers.rs`
14, `drill/drill.rs` 5, `drill/panel.rs` 3, `gerber/mechanical.rs` 2,
`drill/projection.rs` 2, and one each in `plan`, `panel`, `graphic_comparison`,
`copper_projection`, `artwork`, `nc_inspection`). `mechanical.rs:284` loads and prints
**before** `:326` makes the exposed call.

**So the corrected statement is:**

| board stackup names that layer | behaviour |
|---|---|
| `F.Fab` / `F.CrtYd` (KiCad literal) | the finding survives the filter, reaches `unavailable`, and `:50` **HARD-FAILS** the export |
| Datum's own layer-function name (what R29 mandates) | the finding is `continue`d away, `:50` never fires, the export **SUCCEEDS and writes a gerber with the geometry missing** — the only trace is the stderr line emitted at load |

**R29 compliance downgrades a hard fabrication stop to a stderr warning on a successful
export.** That is still a real defect and still a genuine R29 consequence — an output
that *completes* while geometry is missing is worse than one that refuses — but it is
**NOT silent data loss**, and this specification does not claim it is.

**The exposure is PER CALLER, and one caller is immune.** `Option::is_some_and` returns
`false` for `None`, so with `selected_layer = None` the guard never fires, every finding
is pushed, and `:50` bails. Enumerated over `crates/`:

| caller | `selected_layer` | exposure |
|---|---|---|
| `gerber/mechanical.rs:326` | `Some(layer)` | **silenceable by stackup layer name** |
| `gerber/mechanical.rs:404` | `Some(layer)` | **silenceable** |
| `gerber/mechanical/graphic_comparison.rs:94` | `Some(layer)` | **silenceable** |
| `gerber/layers.rs:630` | **`None`** | **IMMUNE** — reports and bails whatever the layers are named |

`layers.rs:630` sits in `preflight_process_set` (`:624`), whose doc comment reads
*"Resolve every planned process adapter before any set artifact or journal mutation."*

**So the severity turns on whether a designer can reach a per-layer mechanical export
without passing preflight — and they can.** Enumerated:

**Four protection states, not two** — verified per site, because a condition asserting
"the set path is protected" would be true of one caller and false of another:

| path | preflight | state |
|---|---|---|
| `gerber/set_export.rs:64` | **unconditional** at `:15` | **PROTECTED** — preflight hard-fails first |
| `manufacturing/scope.rs` → per-layer | **conditional**: `if let Some(plan) = &self.gerber_plan { preflight_process_set(root, plan)? }` (`:51`) | **PROTECTED ONLY IF `gerber_plan.is_some()`** — a manufacturing export with no gerber plan skips preflight entirely and reaches its per-layer exports unguarded |
| **`gerber/layer_commands.rs:73`** | **none** (zero `preflight` occurrences in that file) | **EXPOSED — the graded path.** `ProjectExportGerberMechanicalLayerArgs::run`, a CLI command a designer invokes directly |
| `manufacturing/match.rs:154` | **none** | **EXPOSED, different consequence.** It exports to a temp path read back at `:159` and deleted at `:161`, then panelized — so missing geometry corrupts a **comparison/panelization input** rather than shipping a short artifact. Not graded by condition 33 |

**Therefore the hazard is a completed-but-incomplete artifact, reachable unguarded.** A
designer exporting one mechanical layer on an R29-compliant board gets a **zero exit
code and a written gerber missing the arc**, with a stderr line as the only trace. Under
the set-export flow preflight hard-fails upstream; under the single-layer command nothing
escalates.

**Whether that stderr line reaches a designer at all is a separate and better question**
— stderr is not a designer surface, and CLAUDE.md's usability doctrine makes reachability
the thing that decides whether this is *reported* in product terms. It is **§8 H-16**,
not part of condition 33.

**This is the same defect class as §3.6's unbounded alias list, in its most dangerous
form: standards-compliant naming is what breaks it.** The alias list degrades a
lookup; this one silences a fabrication-safety report. The remap must therefore carry
this reporting path with it, or R29's own compliance introduces a silent data loss that
the pre-remap code would have caught.

**Consequence for R29's verification.** *"Zero KiCad layer literals in native assets"*
is a **vocabulary** test, and both withholding paths pass it. Withholding must be
**observable** — §9.4 condition 33.

**Two withdrawn claims recorded so neither returns.** (1) *"No product code reads
`unassigned_mechanical`; nothing surfaces it to a designer"* — withdrawn; its grep was
scoped to `crates/engine/src/` while its conclusion was product-wide, and the readers
above exist. (2) *"The gerber path drops mechanical geometry silently whenever
`require_fabrication` is false"* and *"silkscreen arcs produce range findings"* — both
withdrawn on the measured caller map and the four-value role match above. The surviving
defect is the **name-keyed filter**, which neither earlier version named.

#### Layer function carries its OUTPUT policy — specified once, not twice

A layer function determines **whether geometry on it may enter manufacturing
output**, and two separate decisions reduce to that one property:

- **Text** needs `TextRenderIntent` (`text/semantic.rs:7`) — `Manufacturing` versus
  `Annotation` and the rest — which is what §3.3's vendor-branding rule and §4.10's
  text field set both depend on.
- **Uncertifiable curves** need the same question answered. Measured: the existing
  artwork-range finding covers **four** layers
  (`pool/footprint_artwork_limit.rs:34-40`), while **111 files** need it on
  `F.SilkS` — a layer whose geometry **is** plotted to CAM. A curve Datum cannot
  certify is a different thing on a documentation layer than on a plotted one.

**DBV2 specifies this ONCE, as a property of layer function:** each surviving layer
declares whether it is a manufacturing output, and both the text intent and the
uncertified-curve admissibility read that one declaration. Specifying it separately
per primitive kind is the redundancy the Lean doctrine forbids.

#### The refactor surface, measured

| category | files | refs |
|---|---:|---:|
| **LEGITIMATE BOUNDARY — keep** (`import/kicad*`, `gui-protocol/kicad_scene_import`, `api/save_kicad`, `schematic_scene_import`) | 18 | 157 |
| **GENUINE LEAK — must be removed** (`engine/src/pool/**` 24, `drc/source_courtyard.rs` 3, `gui-protocol/src/` 52, `gui-render/src/**` 53, `gui-viewport/src/hit.rs` 1) | **23** | **133** |

**The refactor is 133 references across 23 production files in four crates** — a
serious, bounded change, not an unbounded rewrite. The native model itself is only
**4 files and 24 references.** Blast radius if `LayerId` becomes a newtype rather
than a bare `i32`: `LayerId` 460 refs / 101 non-test files; `StackupLayer` 763 / 99;
`StackupLayerType` 384 / 38; `FootprintDrawingLayer` 61 / 10 — most of which pass a
layer identity through without interpreting it.

**Attribution is not asserted.** The owner attributed the inherited vocabulary to
code agents; git history can neither confirm nor deny it, and this specification
makes no claim either way.

