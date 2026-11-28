# DBV2 — Stage one — simulation, 3D, field loss, fabrication and panelization

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** Simulation as a required element class absent from v1, 3D models as asset data rather than provenance, the silent field loss on footprints the converter ACCEPTS, fabrication constraints as structured data rather than glyphs, and panelization's exclusion from the library (DBV2-R33).
>
> **This document GOVERNS.** The disposition of each of those five classes, including R33's exclusion of panelization.
>
> **This document MERELY CITES.** `SHARED_LIBRARY_ASSET_SPEC.md` §9.C C7 for 3D-model ownership. THAT CITATION BINDS NOTHING HERE.
>
> **Upstream.** Child 00 (R33); child 01 (the class decomposition).
> **Downstream.** Child 10 (the import conditions that enforce field retention).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §3.7–§3.11 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 1106–1418 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

---

### 3.7 Simulation is a required element class and v1 has none

**Measured:** no symbol or unit payload carries any model field; `Sim.Device`
appears on **65 of 22,583** source symbols. The corpus supplies almost none of this,
so it is authored data, not imported data.

Required granular elements, carried on **Part**:

- **model type** — primitive / subcircuit / behavioural
- **model source** — inline text, external library reference, or named subcircuit
- **node map** — pin → **positional** SPICE node order. SPICE nodes are ordered
  (a BJT is C-B-E); an unordered map is wrong, not merely incomplete.
- **device and model parameters**
- **corner variants**
- **enable / exclude flag**
- **model provenance, including redistribution rights**

**Structural note, and the reason this is not a new mechanism:** node map and pad
map are one concept. Part binds a Unit's pins to an external ordering — physical for
pads, positional for SPICE nodes. One pin-binding mechanism, used twice.

A `has_simulation_model` flag is a **search affordance over this data, not a
substitute for it.** Revision 0 carried the flag and not the data; see §12.2.

### 3.8 3D models are asset data, not provenance

`Package` owns the model reference plus its placement transform (design record §3A,
governed §9.C C7).

**A 6-DOF pose is NOT sufficient, and this is a correction.** Six degrees of freedom
are three translations and three rotations. **Scale is a seventh, eighth and ninth
independent quantity** and cannot be folded into a pose. Measured 2026-11-25 across
the corpus: **7 footprints declare a non-unit model scale**, and one is
**non-uniform** —

| footprint | declared `(scale (xyz …))` |
|---|---|
| `Connector.pretty/Banana_Jack_1Pin`, `_2Pin`, `_3Pin` | 2, 2, 2 |
| `Oscillator.pretty/Oscillator_SMD_TCXO_G158` | **0.95, 1.08, 1.0** — non-uniform |
| `Connector.pretty/NS-Tech_Grove_1x04_P2mm_Vertical` | 0.3937 ×3 |
| `Fuse.pretty/Fuse_Blade_ATO_directSolder`, `_Mini_directSolder` | 0.39 ×3 |

A single scale factor would corrupt the oscillator; dropping scale entirely would
render a Banana Jack at half size. **DBV2 therefore stores, per model reference:
offset (x,y,z), rotation (x,y,z) and scale (x,y,z) — nine authored values — plus the
reference itself, including a reference that does not currently resolve.**

**Unresolved references are retained, not dropped.** Measured: roughly half of v1's 3D
references are dangling in this installation (**7,354 of 14,817**). A dangling
reference is a recorded fact about the asset; discarding it destroys the only evidence
that a model was ever specified.

**This is a measured defect in the current converter, not a new requirement:**
10,361 of 10,514 candidate footprints declare a source 3D model and the converter
leaves both native model lists empty, keeping the reference only in source
provenance. A further 496 candidates carry multiple `attr` tokens and the converter
reads only the first. Because §6 drops raw source at ship, **an import that does not
carry these fields loses them permanently.** Separately measured: roughly half of
v1's 3D references are dangling in this installation (7,354 of 14,817).

### 3.9 Silent field loss on footprints the converter ACCEPTS

**This is invisible to every refusal count in this specification, and it is the
defect that can let the import meet its number and fail its purpose.**

Measured at the cited sites, the converter sets these to nothing on footprints it
**accepts**:

| field | site | consequence |
|---|---|---|
| `Package.body_dimensions` | `convert.rs:79` | no body L×W; **and no input for the derived courtyard** (§3.4) |
| `Package.package_code` | `convert.rs:75` | `footprint_meta.package_code` is structurally empty, so §6.1's 22.65% parametric families cannot be identified from the record |
| `Package.body_height_nm` | `convert.rs:79-84` | no Z extent; 3D placement and keep-height rules have nothing |
| `Package.ipc_basis`, `standards_basis`, `process_basis` | `convert.rs:79-84` | `footprint_meta.standards_basis` and `density_class` are structurally empty — which is why they measure empty across all 97,567 assets |
| footprint-level equivalents | `convert.rs:98-101` | same, on the footprint record |
| `models_3d` | left empty | **10,361 of 10,514** candidates declare a source 3D model (§3.8) |
| `mounting_type` | reads only the **first** `attr` token | **496** candidates carry several (§3.8) |

#### The largest instance: `descr` and `tags`, on 100% of accepted assets

**Measured 2026-11-25 over all 15,416 corpus files:**

| | |
|---|---:|
| files carrying `(descr …)` | **15,415 — 99.99%** |
| files carrying `(tags …)` | **15,279 — 99.1%** |
| distinct tag tokens (split on whitespace and commas) | **6,674** |

*The tag-token count is **predicate-dependent** — a second session measuring independently
got 6,683 under a slightly different split. It is not load-bearing, and the predicate is
stated so a future reader treats the gap as a predicate difference rather than a
contradiction (§11, rule 9's cousin).*

*A count of how many of these descriptions contain a URL **was** in this table and is
**removed under rule 10**: the only decision it served was datasheet sourcing, which this
document no longer makes (§12.24). It belongs to the import unit, and leaving a figure
here whose decision lives elsewhere is the defect rule 10 names.*

Tag vocabulary, top tokens: `connector` 3,332, `THT` 2,489, `row` 2,293, `pin` 1,986,
`pitch` 1,559, `horizontal` 1,501, `header` 1,439, `SMD` 1,371. A real pair:
`(descr "PCIexpress Bus Edge Connector x1 http://…pdf#page=70")` with `(tags "PCIe")`.

**The two fields fail in different ways and the difference matters:**

- **`tags` is OVERWRITTEN, which is worse than dropped.** `Footprint.tags` and
  `Package.tags` exist in the native model as `HashSet<String>`
  (`pool/footprint.rs:112`, `pool/package.rs:55`), the source populates the concept on
  15,279 assets, and `convert.rs:70` assigns
  `HashSet::from(["source-format:kicad".into()])` — a hardcoded provenance marker —
  to both (`:88`, `:114`). **A dropped field reads as empty and invites investigation;
  an occupied field reads as working.** Anyone checking whether tags survive import sees
  a populated set and concludes they do.
- **`descr` is dropped AND homeless.** `convert.rs` reads `descr` **zero** times. It is
  read in exactly one place — `kicad_footprint_library.rs:84`, inside `catalog()`, which
  builds a `FootprintSummary { name, description }` for a *preview*. So Datum
  demonstrably can reach the field and does not store it. **And the native model has no
  `description` field on `Footprint` or `Package` at all**, so there is nowhere to put it
  even if the converter read it.

**Why this is the largest instance in this specification.** Scale: 100% of accepted
assets, against 20 assets across the four unsupported pad properties (§4.12e). And it
attacks **DBV2-R1** directly — *"a designer completes an ordinary board without leaving
Datum for assets."* A designer finds a part by typing *"connector THT 2 row 2.54 pitch
header"*, and **that is this vocabulary.**

**It also contradicts §4.3's own taxonomy.** `T` means free-text searched, and
`footprint_meta`'s only `T` column is `name`. There is **no description column and no
tags column** on `footprint_meta` or `package_meta` anywhere in this document — they
appear only on `part_meta`. **So DBV2 as written specifies a footprint library searchable
by filename and not by what a part is**, while v1 holds zero Part records, meaning there
is no `part_meta` to carry the search either.

**REQUIRED, and §4.3 is amended accordingly:**

1. `description` (**T**) and `tags` (**F, T**) on `footprint_meta` and `package_meta`.
2. The import carries source `descr` and `tags` **instead of overwriting them**. The
   `source-format:kicad` marker moves to **provenance**, where a provenance marker
   belongs.
3. The native `Footprint`/`Package` model gains a `description` field; `tags` already
   exists and only needs to stop being overwritten.
4. **`datasheet` cannot be written without a recorded `datasheet_basis`, and `derived`
   is not `authored`** (§4.6). That is the schema invariant, and it is all this
   specification needs to say: where a datasheet value comes from is the import unit's
   problem, and the schema refuses an unauthored one by construction rather than by a
   rule about harvesting.

**And §6.1 drops KiCad source before ship**, so none of this is recoverable after the
fact.

#### Unit and symbol axis — two constants, two correct refusals

**Measured 2026-11-25 over 223 `.kicad_sym` libraries / 22,583 symbols.**

**(a) `swap_group` is hardcoded 0** (`pins.rs:81`). §4.3 specifies
`unit_meta.swap_group_count` because pin swapping is a designer operation, and that column
would be **0 on every row.** Same shape as the footprint `tags` constant: the field exists,
is populated, and is populated **wrongly**, so a check asserting the column is present
**passes on the defect** (§9.5 condition 36's reasoning applies verbatim).

**(b) `decoration` is hardcoded `SymbolPinDecoration::None`** (`pins.rs:89`), and
`pins.rs:32` requires the source pin style to be `line`, refusing every other. Measured:
**1,842 non-line pin graphics across 56 libraries** — `inverted` 1,194, `clock` 516,
`input_low` 61, `output_low` 38, `inverted_clock` 28, `clock_low` 3, `non_logic` 2. §3.1
requires pin decorations *(clock, inverted, active-low, edge-triggered, differential)* and
there is no source path and no native field receiving them. **An inverted pin rendered
without its bar is a schematic that reads as the opposite of the circuit.**

**(c) Alternate pin functions are REFUSED — correctly, and the scale is the point.**
`pins.rs:45-47` refuses any pin carrying `(alternate …)`; `:82` sets
`alternates: Vec::new()` unconditionally. Measured: **876,081 alternate declarations
across 47 of 223 libraries.** This is **fail-closed and not silent loss** (§4.12e's
distinction). But `Pin.alternates: Vec<AlternateName>` exists natively and is populated
from nothing, §3.1 requires alternate functions with no source path, and
`unit_meta.has_alternate_functions` would be **false on every row**. **Alternate functions
are how modern MCUs are modelled, so this refuses the families a designer most needs a
library for.**

**(d) Two of twelve electrical types are unmapped.** `pins.rs:15-31` maps ten and refuses
the rest with an interpolated `unsupported electrical pin type {electrical}`. Measured:
`unspecified` 33 pins, `free` 25 — **58 across 13 libraries.** Small, complete, and found
in one command. **Three axes, three self-naming instruments** (§4.12).

**The symbol axis does NOT lose its metadata, and that asymmetry is worth recording.**
`kicad_library/convert.rs:24-37` iterates **every** `(property …)` child and pushes all of
them into `LibrarySymbolField { key, value, position, visible }`, with a doctrine comment
at `:20` saying so. So `Reference`, `Value`, `Footprint`, `Datasheet`, `Description`,
`ki_keywords` and `ki_fp_filters` **are carried** — across 22,583 symbols: `Datasheet` and
`Description` at **100%**, `ki_keywords` **22,218 (98.4%)**, `ki_fp_filters` **21,444
(95%)**. The footprint converter overwrites and drops; the symbol converter carries. **The
symbol defect is therefore not loss but UNREACHABILITY:** the data sits in a generic
key/value bag and §4.3's `symbol_meta` has no description, keywords or datasheet column, so
none of it is queryable.

**The requirement.** A DBV2 import populates every §4.3 column from source where
the source declares it, or records an explicit finding that it does not. **A
15,000-footprint catalog whose records carry no body dimensions and no 3D models has
met the count and failed the requirement.** §9.3 condition 11 grades this as counted
checks over the whole corpus, not samples, and §9.1 condition 1's yield is **not**
sufficient on its own.

**Why it is permanent.** §6.1 drops raw source at ship. A field not carried at
import cannot be recovered afterwards.

### 3.10 Fabrication constraints are structured data, not glyphs

**Measured.** Of the 1,125 text nodes on `Cmts.User` / `Dwgs.User` / `B.SilkS` that
the converter refuses, the top normalized concepts are:

```
 106  pcb edge            30  keep out zone        15  pcb thickness 0 8 mm
  58  keepout             30  mated pcb distance 2 05 mm min
  46  "2"                 30  mated pcb distance 3 69 mm max
  45  board edge          24  cu keepout           15  chamfer 20 degree 0 3 mm
  45  chamfer 30 degree 0 45 mm                    15  mated pcb distance 1 80 mm ref
```

**181 of 1,125 nodes (16.1%) contain both a number and a unit** (`mm`, `um`, `deg`,
`mil`, `inch`). A chamfer angle and depth, a mated-connector clearance and a board
thickness **are dimensions and mechanical constraints.** They sit on a comment layer
because KiCad offered no structured field, not because anyone wanted a glyph.

**The design consequence, and it is the one that matters:** for this subset the
import question is not *"where do we draw the text."* **Capturing the glyph
preserves the picture of a constraint and discards the constraint.** DBV2 therefore
requires structured destinations:

| source text, today | DBV2 destination |
|---|---|
| `"Chamfer 30 degree 0.45 mm"`, `"mated PCB distance 2.05 mm (min)"` | a footprint-level **dimension object** — `{ uuid, from, to, layer, text }` — which **does not exist** (§4.10) |
| `"CU KEEPOUT"`, `"keep out zone"` | a **keepout with a named restriction kind** (§3.4) |
| `"pcb edge"`, `"board edge"` | a **board-edge reference** |
| `"PCB thickness 0.8 mm"` | a **package-body / stackup requirement field** |

**If a constraint is claimed to be machine-evaluable, it carries four things, not a
string:** a **typed magnitude**, its **unit**, the **comparison** it asserts
(`min`, `max`, `nominal`, `reference`), and the **features it relates**. *"mated PCB
distance 2.05 mm min"* is `{ magnitude: 2_050_000 nm, comparison: min, from: <this
footprint's mating face>, to: <the mated board> }`. Without the comparison and the
feature references it is a labelled number that no checker can act on, and DBV2 must
not claim DRC support for it. Measured: the source distinguishes `min`, `max` and
`ref` on the mated-distance family alone (30 / 30 / 15 nodes).

**Which part of the population goes to which destination is not yet determined, and
is an open design item** (§8 H-11). What is settled is that the destinations are
typed fields, that text capture alone is not a fix for this subset, and that a
constraint without the four elements above is captured as annotation rather than
advertised as a checkable rule.

**A disjoint set, recorded so the two are not conflated.** `Cmts.User`, `Dwgs.User`
and `B.SilkS` are **known** to the converter and already mapped to `out.mechanical`;
lines, arcs and polygons on them import today and only *text* refuses. The
"unsupported drawing layer" refusals are a **different and disjoint 118**:
`Edge.Cuts` 102, `F.Mask` 9, `F.Paste` 3, `B.Mask` 2, `F.Cu` 1, `Margin` 1. That set
is already segregated by layer name, so its audit list is enumerable without a
judgement call.

### 3.11 Panelization is NOT a library asset class — DBV2-R33

**Owner-directed.** Recorded here from the design-record session's relay, with the
owner's words quoted; the vendor research supporting it is that session's and its stated
limits are reproduced below.

The owner rejected two things in sequence. First, that a footprint may alter a board
outline at all: *"a footprint should never modify a board outline. edge violations sould
be set by DRC and trigger warnings with a violation is found. sometimes designs require
that compoents footprint must violate the edge DRC. this can be common for board-to-board
or board-to-wire connection headers."* Then, on seeing the panelization cohort: *"I dont
know why panilization edge modification would be done as a footprint. this might be one
of those Kicad-centric mechnisms that I want to becareul not to inherit for datum... I
would argue that this is one of those lazy Kicad elements."*

**DBV2-R33 — the requirement:**

1. **A panel is a separate design scope holding REFERENCES to board designs.** It is not
   a board and not a library asset.
2. **Mouse bites are panel-level drill and rout features**, not footprint geometry.
3. **V-score is annotation plus a clearance constraint**, not geometry.
4. **DBV2 defines no panelization asset class.** The **31** files in
   `Panelization.pretty` — 9 `BreakLine_*` and 22 `MouseBite-{Part,Slot}_*`, measured
   2026-11-25 — are **refused with a recorded reason naming the absent panel scope**
   (§4.11's finding mechanism), not imported as footprints and not silently dropped.

   **31 is the correct scope and the distinction matters:** only **20** of the 31 carry
   `Edge.Cuts` geometry at all. **R33 removes the asset CLASS, not merely its
   profile-bearing members**, so all 31 leave the library rather than the 20. A figure
   pairing "the panelization files" with a node total drawn from the Edge.Cuts-bearing
   subset is two counts at two scales (§11, rule 3's detection heuristic).
5. **Whether Datum builds a panel scope is a ROADMAP question, not a DBV2 one.** R33
   constrains only what the library holds.

**Item 5 is a scope boundary, not a formality.** This section must not grow into a
panel-editor specification inside a database specification — that is §10's contamination
in a new costume, and the §12.16 lesson applies directly.

**Corroboration from the output standard, verified against text this project holds**
(`docs/standards/GERBER_X2_LAYER_FUNCTIONS.md`, §3.6): mouse bites appear as
`NonPlated,i,j,(NPTH|Blind|Buried),Rout` — drill and rout data — and v-score has its own
`Vcut` / `Vcutmap` function, *"a drawing with v-cut or scoring information."* **Neither
is a component-level construct in the format Datum emits.** Two independent lines, since
the vendor research and the output vocabulary were examined separately.

**Evidence limits, reproduced rather than smoothed over.** The Altium half rests on that
vendor's own object-model and panelization documentation (an embedded board array is *"a
primitive design object"* on its own PCB document, referencing a source PCB). The Allegro
half is confirmed as to the Panel Editor's existence and its drawing-detail output but
**not** as to interaction steps, because Cadence's Manufacturing Option documentation was
not read. And *"no source describes panelization via a library component in either tool"*
is **absence of evidence, not proof** — though it is absent across every source consulted.
**This specification makes the schema claim (no panelization asset class) and not the
stronger claim (no professional tool models it that way).**

---

