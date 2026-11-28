# DBV2 — Stage two — padstack shape and the board-profile question

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The four padstack decisions the current type cannot express, and the RESERVED question of a footprint contributing geometry to the board profile.
>
> **This document GOVERNS.** The padstack shape requirements for DBV2. The board-profile contribution is RESERVED — no mechanism is specified here, so there may be nothing to decide (H-14, child 08).
>
> **This document MERELY CITES.** `SHARED_LIBRARY_ASSET_SPEC.md` §9.C C6 (payload composition) and C7 (`padstack_ref` plus non-mutating overrides). BOTH BIND IN THAT DOCUMENT, NOT THIS ONE. Note for implementers: the SHARED PADSTACK ARCHITECTURE IS C7, not C6 — C6 carries no reuse rule. Child 06 (§5.3) cites C6 for a mechanism C6 does not contain; that misattribution is recorded, not corrected, in this move-only split.
>
> **Upstream.** Child 04 (the envelope these land in); child 02 (process fields).
> **Downstream.** `docs/decisions/PRODUCT_MECHANICS_068_SHARED_PADSTACK_IDENTITY.md`; the content-address contract in `.datum/scratch/dat-dbv2-library-delivery-lyco/content-address-definition.md`; `crates/engine/src/substrate/padstack_content_address.rs`.
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §4.12–§4.13 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 2273–2592 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

---

### 4.12 Padstack shape — four decisions the current type cannot express

Each is measured, each blocks a named refusal family, and each has an existing
in-model precedent so none is a new mechanism.

**(a) Electrical clearance — 29 assets, and the observed first refusal on all 10
fiducials.**
`Padstack` (`pool/padstack.rs:14-46`) carries `annular_ring_nm`, `thermal`,
`antipad`, `mask_policy`, `paste_policy` and **no electrical clearance field at
all**, so the converter's per-pad allowlist (`pads.rs:79-99`) drops an authored
manufacturing value.

> **Trap, verified 2026-11-25 — do not wire the existing field.** A grep finds
> `pub clearance_nm: Option<i64>` at `pool/padstack.rs:200`. **It belongs to
> `PadstackAntipad`** (struct at `:198-203`), which is the void around a pad where it
> passes through a plane. That is a **different physical quantity** from the pad's
> electrical clearance to other nets. Reusing it would conflate a plane void with a
> net-to-net rule. The field required below is new.

```
Padstack.clearance: PadstackClearancePolicy
enum PadstackClearancePolicy { Inherit, OverrideNm(i64) }
```

**The Inherit/Override split is mandatory, not cosmetic** — without it DBV2 cannot
distinguish *"the rule set's minimum applies"* from *"the author pinned 0.2 mm
here."* The precedent is exact: `PadstackMaskPolicy { Tented, Inherit,
ExpansionNm(i64) }` already exists at `padstack.rs:37`.

**Measured 2026-11-25: this allowlist is the first refusal on all 10 fiducials, and
the complete blocker on 9 of them.** `Fiducial_Cross_1.5mm_Mask2mm` also carries an
unnamed `smd custom` pad and therefore needs §4.12c/§4.12d as well, on a separate
converter path. **A clearance fix alone recovers 9, not 10** — see §9.1 condition 3,
which this gates and which grades successful import and placement rather than the
removal of one refusal.

**(b) Plated bore geometry — 133 assets.** `Padstack.drill_nm: Option<i64>`
(`padstack.rs:31`) is a single diameter. Measured source: **383 `(drill oval w h)`**
nodes and **363 `(drill d (offset x y))`** nodes; 130 files oval, 20 offset, 3 both.

```
Padstack.drill: Option<PadstackBore>
enum PadstackBore { Round { diameter_nm: i64 },
                    Slot  { diameter_nm: i64, half_span_nm: Point } }
Padstack.bore_offset_nm: Option<Point>
```

**Datum already represents this slot — on the wrong type.** `MountingHole` carries
`slot_half_span_nm: Option<Point>`, so Datum can describe a slot for a hole with
**no copper** and cannot describe the same slot when it is **plated.** The `Slot`
arm above is that existing pair, so the two **unify rather than duplicate** — Lean:
one slot representation, configured per padstack class.

`bore_offset_nm` is a **different concept** from the existing
`routing_anchor_offset_nm` (`padstack.rs:25`), which displaces an undrilled SMD land
from its routing point. A plated bore displaced inside its land is the drill moving
relative to the copper. **DBV2 names both and conflates neither.**

**Open sub-decision (§8 H-13):** whether a slot is stored as **(axes, angle)** or as
an **end-to-end centreline.** The existing parity constraint (`slots.rs:18` rejects
an odd axis difference) exists *only because of the axes form*; the centreline form
removes it.

**(c) `PolygonLand` — four undecided properties, 366 assets (203 + 84 + 44 + 35).**
This is one coherent rework of one existing type, and it is entirely unspecified
today.

| property | assets | what the source carries |
|---|---:|---|
| anchor shape | **84** | one token — `(anchor rect)` instead of `(anchor circle)`. The corpus has **no third variant**, so `anchor_diameter_nm: i64` → `enum LandAnchor { Circle { diameter_nm }, Rect { size_nm: Point } }` |
| authored stroke width | **44** | a nonzero `gr_poly` width — an outline grown by a stroke, not a filled boundary. Needs `stroke_width_nm` **and** a statement of whether the stored boundary is the authored path or the grown outline |
| admissibility over a through bore | **35** | a polygon land on a drilled hole. Needs a rule, and the polygon's reference point for that case |
| arc segments in the boundary | 6 printed, plus measured `gr_circle`-only (269) and `gr_arc`+`gr_line` (388+) custom-pad nodes behind earlier guards | the boundary is not a vertex list |

**(e) Pad corner chamfer — a STRUCTURED source field the converter and this
specification both ignore.** Measured 2026-11-25: **12** corpus files carry pad chamfer
as typed source data, not as text — `(chamfer_ratio 0.41)` plus `(chamfer <corners>)`
with **16 corner declarations across 5 distinct combinations** (`top_left` 7,
`bottom_right` 3, `top_right` 2, `top_left top_right` 2, `bottom_left` 2).

**The schema gap is real: `Padstack` has nowhere to put it, so a chamfered roundrect
land cannot be REPRESENTED.** That is what this item fixes.

> **CORRECTED, and the direction of the error matters.** An earlier revision of this item
> said the land *"imports as an unchamfered one — §3.9's silent-loss class."* **That is
> false. It does not import at all.** The census already carries it:
>
> ```
> current-converter-census.txt:23
> REFUSE  12  Import("KiCad footprint library: pad #: unsupported chamfer_ratio")
> ```
>
> The same twelve files, refusing explicitly, and **inside the 1,758 the whole time.**
> §3.9 is *"silent field loss on footprints the converter ACCEPTS"* and these are not
> accepted. **Filing them there described the converter as worse than it is**, and the
> actual behaviour is what this project asks for: **fail-closed on an unrecognised pad
> property** rather than quietly emitting a wrong land. Recording a correct refusal as
> silent data loss is the same error class as recording a withdrawn figure as evidence,
> pointed at code instead of at a number.
>
> **Both readings justify the field; only one is a data-integrity defect.** The gap costs
> twelve *refused* assets today, not twelve silently wrong ones. The refusal is a tail
> cause, outside the eight-fix list, so the field is also worth 12 to the yield.

#### Why a grep of the converter found nothing — and the instrument that replaces it

`grep -rn chamfer` over `crates/engine/src/import/kicad_footprint_library/` and
`crates/engine/src/pool/` genuinely returns nothing, **and that grep cannot work**, because
the refusal text does not exist in the source. `pads.rs` enumerates every pad child node,
matches it against an allowlist, and **interpolates the offending tag's own name** into the
message:

```rust
for child in node.items().iter().skip(4) {
    if !matches!(child.tag(), Some("at"|"size"|…|"uuid"|"tstamp")) {
        return Err(refusal(format!(
            "pad {index}: unsupported {}", child.tag().unwrap_or("feature"))));
    }
}
```

**So the complete set of pad properties Datum cannot represent is enumerable from the
census without reading any code** — the `pad #: unsupported X` lines *are* that list:

| unsupported pad property | refusals |
|---|---:|
| `shape custom` | 203 |
| `clearance` | 29 |
| stencil-only overrides, drill or terminal | 13 |
| **`chamfer_ratio`** | **12** |
| `rect_delta` | 4 |
| `remove_unused_layers` | 3 |
| `shape trapezoid` | 1 |
| `thermal_bridge_width` | 1 |

**The footprint axis has the SAME instrument, and its second list is the one that
matters.** `drawings.rs:30-58` walks the footprint's root children against **two**
allowlists: the tags it handles (`fp_line` … `property`), then the tags it **tolerates
and `continue`s past**, refusing anything else with the same interpolated
`format!("unsupported source feature {tag}")`. So the footprint axis enumerates its
refusals from the census identically — `net_tie_pad_groups` 25, `clearance` 15,
`group` 12.

**But the SECOND list is an adopt-axis enumeration, not a reject-axis one: it is the set
of source features Datum ADMITS AND IGNORES.** Walking it token by token against the
converter:

| tolerated token | consumed elsewhere? |
|---|---|
| `zone_connect`, `attr`, `model`, `solder_mask_margin`, `solder_paste_*` | **yes** — read in `convert.rs`, `pads.rs`, `mounting_holes.rs` |
| **`descr`** | **no** — `convert.rs` reads it zero times (§3.9) |
| **`tags`** | **no** — read nowhere; the native field is overwritten (§3.9) |
| `embedded_fonts` | no, and defensibly so |

**That list is where §11's rule-8 inverse becomes actionable**: a tolerate-and-ignore
allowlist is a machine-readable statement of *what the source models that this
implementation has chosen not to adopt.* It found the largest data loss in this
specification (§3.9), and it had been sitting in the same function as the refusal guard
that two sessions read repeatedly while tracing what the converter **rejects**.

**ALL FOUR AXES NOW SWEPT — and every one returned a finding.** §3's contents were
originally assembled by asking what to reject and what the corpus refuses; the adopt-axis
question has since been put to each converter axis through its own tolerate-and-ignore or
allowlist-plus-interpolate guard:

| axis | instrument site | what the sweep found |
|---|---|---|
| **pad** | `pads.rs:98-101` allowlist + interpolation | 4 unsupported properties, 20 assets; 3 of them still unspecified (§4.12e) |
| **footprint** | `drawings.rs:30-58` two allowlists | `descr` dropped **and homeless**, `tags` **overwritten** — 100% of accepted assets (§3.9) |
| **symbol** | `kicad_library/convert.rs:24-37` | **no loss** — every source property is carried into `LibrarySymbolField`. The defect is **unreachability**: 100%/98.4%/95% coverage with no queryable column until this revision |
| **unit / pin** | `pins.rs:15-31`, `:45`, `:81`, `:89` | the **pin number on the wrong object** (§3.1); `swap_group` and `decoration` hardcoded; alternates refused at **876,081** declarations; 2 of 12 electrical types unmapped |

**Four axes, four self-naming instruments, four findings.** The symbol axis is the one
that came back clean on loss, and that asymmetry is itself the result — the footprint
converter overwrites and drops where the symbol converter carries.

**So §3 is no longer "incomplete by a known method."** The method has been run on every
axis, and what remains is the disposition of what it found, not an unexamined surface.
That is a smaller claim than completeness and a stronger one than coverage.

**This is an instrument, not a defect, and it is the inverse of §11's rule 3: here a
matcher cannot under-report, because the data names itself.** A future session enumerates
this gap from the census rather than grepping the converter for tokens that are never
written in it — which is exactly the trap the grep above fell into. **`rect_delta`,
`remove_unused_layers` and `thermal_bridge_width` are on that list and are NOT yet
specified anywhere in this document**; they are the same class as `chamfer_ratio` and want
the same treatment.

```
PadstackAperture::RoundRect { ..., chamfer_ratio: Option<i32>,   // micro-ratio, exact
                                   chamfered_corners: CornerSet }
```

**A declared RATIO and a selected CORNER are independent, and the pair must not collapse
into one field.** Measured in the 12 source files: `(chamfer_ratio 0.41)` states *how
much*, `(chamfer top_left)` states *which corners*, and the corner set took **five distinct
combinations** — `top_left` 7, `bottom_right` 3, `top_right` 2, `top_left top_right` 2,
`bottom_left` 2. A ratio with no corner set is **a magnitude with no geometry**; a corner
set with no ratio is **a selection with no dimension**. Both are representable and neither
implies the other.

**The corner selection is ORIENTATION-BEARING, which is what makes it easy to get wrong.**
`top_left` names a corner in the **pad's own frame**, so a rotated pad's `top_left` is not
the board's top-left. §9.5 condition 29 therefore requires two specimens, one of them
rotated and checked on its physical layer.

**Why this item exists at all, and it is the method rather than the finding:** it was
found by chasing the 70-vs-72 predicate difference above. Of the 84 corpus files
mentioning `chamfer`, 72 are the card-edge free text, and the remaining **12 are this** —
a third, unrelated sense of the same word, carried structurally. Three senses of one
token: a dimensioned edge spec as a glyph, an edge setback as a glyph, and a pad corner
property as typed data. **Only the third is modelled correctly by the source, and it is
the one both the converter and this specification missed.**

**(d) A copper land may have no terminal name.** Measured: the 204 files behind
*"unsupported shape custom"* reach it because the custom pad has an **empty name**
(`pads.rs:150`), and **724 of `Mounting_Wuerth`'s custom pad nodes are exactly
that.** `PadstackAperture::Polygon(PolygonLand)` already exists (`padstack.rs:100`),
so this is **not a geometry limit** — it is §3.3's unnamed-asset question arriving
through a second door. DBV2 states that a `Pad` may exist with an empty name and
contribute no `PackageTerminal`, which the converter already does at
`convert.rs:51-52`.

**Costing consequence:** families #1 (322) and #3 (203) are **one decision, not
two.** Fixing the padless class without the unnamed-land rule moves neither.

### 4.13 A footprint may contribute geometry to the BOARD PROFILE — new mechanism

**102 refusals, but the justification is correctness, not the count.** Measured: 181
files carry a drawing on `Edge.Cuts` — **1,107 `fp_line`, 355 `fp_arc`, 90 `fp_rect`**
nodes. `Edge.Cuts` is not one of `FootprintDrawingLayer`'s ten variants and has no
home in the model.

**`Edge.Cuts` inside a footprint is not artwork.** It is a **board fabrication
feature contributed by a component** — a castellation, a connector cut-out, a milled
relief. Mapping it to `UserDrawings` would be the KiCad failure mode repeated inside
Datum: a drawn line where a routing instruction belongs. **Today, placing such a
footprint silently omits a required cut-out.**

#### NARROWED by DBV2-R33 and by §6C of the design record — most of this is withdrawn

**The owner's first ruling forecloses the general form:** *"a footprint should never
modify a board outline. edge violations sould be set by DRC and trigger warnings"*
(§3.11). So a footprint does **not** contribute geometry to the board profile as a
general capability, and the four-variant kind enumeration below is withdrawn:

| former variant | disposition |
|---|---|
| **Panelization** (mouse bites, break lines) | **REMOVED — DBV2-R33.** Panel-level drill and rout in a separate design scope; 31 files refuse with a recorded reason (§3.11). This carried most of the general capability's justification, and it has left |
| **Castellation** | **REMOVED — belongs on `Padstack`.** The standard models it as a castellated drill plus a castellated pad, not a profile feature (§4.12b's bore work is its home) |
| **Milling** | **REMOVED.** It is a process label (`Rout`), not a feature kind, and it has no derivation: every one of the 1,552 `Edge.Cuts` nodes measured carries a draughting stroke of 0.05–0.381 mm and **no tool diameter**. Any process axis takes the standard's own `Rout \| Depthrout \| Vcut` |
| **Edge / card edge** | **RESERVED, NOT RESOLVED.** The owner has explicitly held this for a separate conversation: *"then we can have a talk about fringe cases like card-edge finger type connections"* |

**What remains open, measured 2026-11-25 so the next reader has the cohort:**

- **Card edge — 92 `Edge.Cuts`-bearing files, 1,155 nodes, 74% of all 1,552 corpus
  `Edge.Cuts` nodes.** Entirely two libraries: `Connector_PCBEdge.pretty` (47 files, 666
  nodes) and `Connector_Samtec_HSEC8.pretty` (45 files, 489 nodes).

  **The edge-finish specification is carried as free text, and it has TWO datums, not
  one.** Measured 2026-11-25, and the second only surfaced because two sessions used
  different predicates and compared the difference instead of arguing about which
  predicate was right:

  | predicate | files | what it finds |
  |---|---:|---|
  | `Chamfer <n> degree` — a dimensioned spec | **70** | e.g. *"Chamfer 30 degree 1 mm"*. **All 70 are inside the two card-edge libraries** |
  | any `chamfer` mention within those two libraries | **72** | the 70 above plus 2 more |
  | **the 2-file difference** | **2** | `SODIMM-200_1.8V_Card_edge` and `SODIMM-200_2.5V_Card_edge`, both carrying *"Optional PCB chamfer setback:"* |

  **A setback is a third edge-finish datum that an angle-and-depth field cannot hold.**
  So whatever type carries this needs **setback distance alongside angle and depth**, or
  setback needs its own field. Both counts were right under their own predicates; the
  **gap** is the finding.

  This is §3.10's constraint-as-glyph defect on the one cohort where the geometry is a
  board-edge requirement rather than annotation.

  > **A correction to this specification's own earlier wording.** A previous revision
  > recorded that *"the token `EdgeBevel` does not occur anywhere in the corpus (0
  > files)"* as a correction to a relayed figure. **The grep was right and the
  > correction was mis-aimed.** `EdgeBevel` was proposed as a **Datum type name**, not
  > reported as a corpus token — the corpus token reported throughout was `Chamfer`. A
  > measurement of a proposed type name cannot refute a corpus claim nobody made. What
  > survives is a **naming** point and it is adopted: the domain's and the corpus's word
  > is *chamfer*, so the Datum field takes that token rather than a synonym the domain
  > does not use. **The error shape is logged in §11:** a measurement can be correct and
  > still not be about the claim it is offered against, so *what a figure is a
  > measurement of* is a separate check from the figure.
- **Cut-outs — roughly 100 assets, 288 nodes.** Undecided.

**No replacement mechanism is specified here**, because the owner's DRC framing points
at a different one — an edge violation is a *warning a designer may knowingly accept*,
not geometry a footprint imposes — and that is a rules-domain decision this document does
not own.

> **THE MERGE INSTRUCTION IS WITHDRAWN — it contradicted §3.11 in committed text.** An
> earlier revision of this subsection said *"the placement resolver merges these into the
> board outline."* §3.11 records the owner's direction that **a footprint must never
> modify a board outline** and that edge violations belong in **DRC**: *"edge violations
> sould be set by DRC and trigger warnings with a violation is found. sometimes designs
> require that compoents footprint must violate the edge DRC."* A resolver that merges
> footprint geometry into the authored outline is exactly the mechanism that direction
> forbids, and the two statements sat four sections apart for several revisions.
>
> **DBV2 specifies no merge, and no footprint-authored modification of the board
> outline.** The authored outline and its fabrication profile are the board's, and they
> are unchanged by placing, moving or removing any footprint. §9.5 condition 39 grades
> that invariant.

**What a footprint may carry instead is undecided and reserved.** The remaining cohorts —
card edge (92 files, 1,155 nodes) and roughly 100 cut-outs (288 nodes) — stay under
**§8 H-14**, which the owner has explicitly reserved. External vocabulary exists if a
mechanism is ever authorized: Gerber X2 `.FileFunction` `Profile,(P|NP)` (§3.6). **No such
mechanism is specified here**, and because none is, the new-mechanism decision H-14 once
carried for `BoardProfileContribution` is **not** live — H-14 is now a reserved product
question, not a pending gate.

---

