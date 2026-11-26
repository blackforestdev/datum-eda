# Layer identity remap and dependency refactor — specification and rollout plan

**Status: DRAFT. NOT ACTIVE. NOT AUTHORIZED FOR IMPLEMENTATION.**
Activation requires `PRODUCT_MECHANICS_067` (owner-only; `docs/decisions/` tops
out at 066), an ETM route with sources and consumers reconciled in the same
change, and roadmap placement. Until those exist this file is a draft, not an
authority. It is deliberately NOT committed as an active specification, because
an orphan specification is forbidden.

Tracker: `dat-layer-identity-remap-qha1` with children `.1`–`.5`.
Evidence of record: `LIBRARY_DATABASE_DBV2_DESIGN.md` §3P, §3Q, §3R (DBV2-R29).

## 1. Requirement — DBV2-R29, owner directed 2026-11-24

> Datum's layer identity must not be KiCad's. Layer function is carried by
> Datum's own typed vocabulary, mapped to a published standard. Foreign layer
> names and foreign layer numbers are legal ONLY inside import and export
> boundary modules. Every load-bearing dependency on the inherited scheme is
> refactored onto the new vocabulary; the inherited strings are DELETED from the
> native model, the GUI protocol and the renderer, not aliased or extended.

The owner's words, recorded because the reasoning is the requirement:

> *"if datum has inherited the layer naming schema from kicad I argue that it
> needs to be remapped and the load bearing dependencies neet to be refactored
> to the properly mapped naming schema that is based on standards complience and
> professional tools … this need to be documented and it is a trainwreck."*

## 2. The defect

The inheritance is three levels deep and sits in the engine/GUI wire format.

```
KiCad layer NUMBER -> Datum LayerId (the same integer)
                   -> KiCad layer NAME (table lookup)
                   -> Datum behaviour (string suffix match)
```

| site | what it does |
|---|---|
| `crates/engine/src/ir/geometry.rs:108` | `pub type LayerId = i32;` — carries KiCad's layer numbering |
| `crates/gui-protocol/src/lib.rs:2443-2462` | `inferred_scene_layer_name()` maps those integers to KiCad names: `0 => "F.Cu"`, `41 => "Cmts.User"`, `47 => "F.CrtYd"`, … |
| `crates/gui-protocol/src/lib.rs:2475-2498` | behaviour by suffix match: `.ends_with(".Cu")`, `.ends_with(".SilkS")`, `.ends_with(".CrtYd")`, `== "Edge.Cuts"` |
| `crates/engine/src/pool/footprint_drawing.rs:207-258` | native model resolves a typed `FootprintDrawingLayer` to a `LayerId` by case-insensitive match against KiCad literals, with an alias list |

`F.CrtYd` and `Cmts.User` are KiCad abbreviations. They are not drawn from any
standards vocabulary.

**Root cause, and it is the older fault.** `crates/engine/src/board/stackup.rs:49`
— `StackupLayerType` has six variants and `Mechanical` collapses FIVE distinct
functions (courtyard, adhesive, fabrication, user comments, user drawings). Layer
function cannot be read from the type, so `StackupLayer.name: String` became the
only discriminator. Dates: the under-typed stackup is `0afd07ea` 2026-03-28; the
commit that made KiCad names load-bearing in placement is `748a3b98` 2026-11-21.
**The second could not have happened without the first.** A remap that fixes only
the recent commit leaves the cause in place and the alias list grows back.

**The alias list is the defect, not the fix.** The match also accepts
`"Bottom Silkscreen"`, `"Top Silkscreen"`, `"F.Adhesive"`, `"User.Comments"`,
`"User.Drawings"`. An alias table is unbounded by construction: every new naming
convention needs another entry and nothing tells the author which conventions
exist.

**The output end has no vocabulary at all.** A grep for `%TF` and `TF.` across
`crates/engine/src/export/*.rs` returns nothing — no Gerber X2 file-function
attributes. `export/gerber_mechanical.rs:15` takes a bare `i32` and emits RS-274X
with no layer identity in the artifact. So the inherited vocabulary is a purely
INTERNAL routing key: load-bearing in placement, invisible to the designer,
absent from the CAM.

## 3. Measured scope

KiCad layer literals (`CrtYd`, `Adhes`, `Cmts.User`, `Dwgs.User`, `SilkS`,
`F.Fab`, `B.Fab`, `F.Cu`, `B.Cu`, `Edge.Cuts`) in non-test `.rs` files:

| category | files | refs |
|---|---|---|
| **legitimate boundary — KEEP** (`engine/src/import/kicad/**` 56, `engine/src/import/kicad_footprint_library/**` 53, `gui-protocol/src/kicad_scene_import/**` 37, `engine/src/api/save_kicad/**` 6, `gui-protocol/src/schematic_scene_import/**` 5) | 18 | 157 |
| **GENUINE LEAK — REMOVE** (`gui-render/src/**` 53, `gui-protocol/src/` 52, `engine/src/pool/**` 24, `engine/src/drc/source_courtyard.rs` 3, `gui-viewport/src/hit.rs` 1) | **23** | **133** |

Supporting type surface — the blast radius if `LayerId` becomes a newtype rather
than a bare `i32`: `LayerId` 460 refs / 101 files; `StackupLayer` 763 / 99;
`StackupLayerType` 384 / 38; `FootprintDrawingLayer` 61 / 10. Most of those sites
pass a layer identity through without interpreting it.

**Recorded so the scale is not overstated either.** This is a real refactor
concentrated in four crates and 23 files. It is not an unbounded rewrite, and the
native model itself is only 4 files and 24 references.

## 4. The blocking dependency — the remap target is unknown

It is established that the inherited names are not standards-derived. It is **NOT
established what a compliant vocabulary says.** No standards text is held.

**A remap cannot be specified against an unacquired target.** Writing a mapping
table from recalled enumerations would be the invented-vocabulary failure — the
same class as an invented threshold under PM051 — and would hand the refactor a
second unverified scheme to inherit.

Candidates. **ALL UNVERIFIED, NO TEXTS HELD, enumerations deliberately not
written in this document:**

| candidate | document |
|---|---|
| Gerber X2 layer file function | Ucamco, *The Gerber Layer Format Specification* |
| IPC-2581 `LayerFunction` | IPC-2581 |
| ODB++ layer types | ODB++ specification |

**Recommendation: acquire Gerber X2 first.** Cheapest to obtain, it is the format
Datum already writes, and since Datum emits no `%TF` attributes at all, one
acquisition closes both the remap target and the missing output vocabulary.
Owner-only under PM029, with license obligations recorded in the numbered
decision. Standards source texts are never committed to this PUBLIC repository.

Tracker: `dat-layer-identity-remap-qha1.2`. **This blocks every phase below.**

### 4.1 The remap is not only a mapping — each inherited layer needs a SURVIVAL decision

Added 2026-11-24 after the adhesive measurement (`LIBRARY_DATABASE_DBV2_DESIGN.md`
§3S). The remap was first specified as vocabulary in, vocabulary out. It also has
to decide **which inherited layers survive at all**, and that is a product
decision per layer rather than a table lookup.

Adhesive is the case that makes it unmissable:

- `F.Adhes` appears in **82 of 15,416 corpus files (0.53%)**; `F.Paste` and
  `F.Mask` appear 242,683 and 241,213 times in the same scan.
- **`B.Adhes` is referenced by nothing in the corpus** — and bottom-side glue is
  the only case the process existed for. Datum nonetheless carries `BackAdhesive`
  as an enum variant, with an alias `"B.Adhesive"`, KiCad layer number 32 in two
  tables, and a wire-format entry.
- **26 of the 82 files have zero filled adhesive nodes** — outline rings only.
  `Inductor_SMD/L_12x12mm_H6mm` carries three unfilled concentric circles, radii
  ≈0.21 / 0.55 / 0.9 mm, stroke width 0.38 mm each. A ring whose stroke exceeds
  its own radius is not a dispensable deposit; it is a body illustration drawn on
  a manufacturing-process layer.

**A naive mapping would hand a fab 26 files' worth of decorative rings as
glue-dispense instructions.** So before any mapping table is written, the
specification requires one survival decision for each of the ten
`FootprintDrawingLayer` variants: carried forward and mapped, dropped, or carried
with its misfiled instances routed to the rework campaign under DBV2-R25's origin
criterion.

**RESOLVED FOR ADHESIVE, owner 2026-11-24 (DBV2-R30).** `FrontAdhesive` and
`BackAdhesive` are REMOVED from Datum's vocabulary and the 82 assets are FLAGGED
for the triage pass. The question of whether a candidate vocabulary contains a
glue function is therefore moot for Datum — it is not carried either way.

Two further measurements made the decision clean, and one of them constrains how
it is executed:

- **The two meanings separate perfectly by producer, zero exceptions.**
  `kicad-footprint-generator` wrote all 56 single-filled-circle glue dots;
  `pcbnew` wrote all 26 outline-ring files. A partition, not a tendency.
- **`_HandSoldering` variants are 55x enriched** among adhesive-bearing assets
  (25 of 82 = 30.5%, against a 0.6% corpus baseline), and all 25 are in the
  generated glue-dot class. A part that is both hand-solderable and glued down is
  self-contradictory as a process description, which identifies the adhesive
  geometry as a generator-template assumption rather than a per-part decision.
- **CAUTION — removal is TWO operations.** Deleting the vocabulary is correct for
  all 82. Deleting the GEOMETRY is correct for the 56 glue dots and is DATA LOSS
  for the 26 ring files, whose circles are body or winding illustrations misfiled
  onto a process layer. Those must be RELAYERED to fabrication or user-drawings,
  not dropped. See `LIBRARY_DATABASE_DBV2_DESIGN.md` §3T Finding 3.

**REFRAMED AGAIN, owner 2026-11-24 (DBV2-R31) — adhesive becomes a typed field, not
a deletion.** The binary above ("map it or drop it") was false. Datum already
carries process features as typed collections on `Footprint`
(`pool/footprint.rs:80-86`: `pour_keepouts`, `mounting_holes`, `stencil_windows`,
`mask_openings`), and `{ uuid, face, center, diameter_nm }` expresses the 56 glue
dots exactly. One struct, four precedents, no new mechanism.

**The type also performs the triage**, which retires the data-loss caution above:
a deposit has a centre and a diameter, so the 26 unfilled-ring files cannot be
expressed as deposits and fall out automatically for relayering. No per-file
judgement is needed, and the producer partition predicts the split exactly.

**So the remaining question is not which layers survive.** It is which variants are
process features belonging in typed fields and which are genuinely drawing layers.
`qha1.6` stays open for the nine, and §3U Finding 4 records that **courtyard is
already modelled BOTH ways** — `courtyard: Polygon` at `footprint.rs:89` alongside
`FrontCourtyard`/`BackCourtyard` layer variants — a redundant representation of one
capability, and the strongest corroboration that this is the general fix.

## 5. Rollout plan

Each phase is one PM059 one-task unit with its done statement fixed before work
starts and never extensible from inside the work. Phases are sequential except
where noted. No phase may begin before its gate passes.

### Phase 0 — acquire the vocabulary — OWNER, PM029
**Gate in:** owner decision. **Gate out:** one vocabulary acquired, its license
obligations recorded in PM067.
**Done:** the ratified decision names the vocabulary and the exact layer-function
values Datum will carry.
Nothing below can start correctly without this. Tracker `qha1.2`.

### Phase 1 — establish what a designer sees when artwork is withheld — READ-ONLY, NO GATE
**Runs in parallel with Phase 0.** Independent of the vocabulary.

**Premise revised 2026-11-24.** An earlier draft called this "verify the
silent-drop claim" and asserted that nothing reads `unassigned_mechanical`. That
was wrong — the grep was scoped to one crate and the conclusion stated about the
product. Two product readers exist:

| path | reported? | geometry emitted? |
|---|---|---|
| gerber **with** `require_fabrication` — `cli/src/commands/gerber/artwork.rs:37-41`, bails at `:50-51` | yes, hard failure | no |
| GUI board graphics — `gui-protocol/src/native_board_graphics.rs:111-116`, per-reference notice | yes, notice | no |
| gerber **without** `require_fabrication` — message `:37` and bail `:50` both gated on the flag | **no** | no |

**Done:** a test builds a stackup with non-KiCad mechanical layer names, places a
footprint carrying courtyard and fabrication drawings, and reports (a) whether the
`native_board_graphics` notice reaches a designer's screen, (b) what a designer
sees on a gerber run without `require_fabrication`, and (c) the geometry count
that reaches output in each of the three paths.

The defect under test is "refuses or annotates, then withholds" — not quiet loss.
`pool/footprint_drawing.rs:270-277` is still the site, and a standards-compliant
stackup still costs the artwork. Tracker `qha1.3`.

### Phase 2 — type the layer function — ROOT CAUSE
**Gate in:** Phase 0 complete.
**Done:** a designer's stackup distinguishes courtyard, adhesive, fabrication,
comments and drawings by TYPE, and `StackupLayer.name` is a label with no routing
authority — for exactly the layers the section 4.1 survival decision retained, and
no others.
This kills the 2026-03-28 cause. Tracker `qha1.1`.

### Phase 3 — delete the native-model string matches
**Gate in:** Phase 2 complete.
**Done:** `pool/footprint_drawing.rs`, `pool/footprint_courtyard.rs`,
`pool/footprint_artwork_limit.rs`, `pool/mounting_hole.rs` and
`drc/source_courtyard.rs` contain no KiCad layer literal, and footprint artwork
still reaches the board on placement.
**Delete, do not extend.** 27 of the 133 leak references.

### Phase 4 — give `LayerId` its own identity
**Gate in:** Phase 3 complete. **The largest-risk phase** — 460 references.
**Done:** a Datum layer number is not a KiCad layer number, and no import or
export path has changed behaviour.
Candidate: a newtype whose construction is unavailable outside boundary modules.
Sequencing inside this phase is deferred to its own grant.

### Phase 5 — refactor the protocol and renderer
**Gate in:** Phase 4 complete. 105 of the 133 leak references.
**Done:** `gui-protocol` and `gui-render` decide rendering and hit behaviour from
the typed layer function, `inferred_scene_layer_name()` is gone, and no suffix
match on a layer name remains.

### Phase 6 — emit the vocabulary in CAM output
**Gate in:** Phase 0 complete; independent of Phases 2–5 and may run in parallel
with them.
**Done:** a designer's exported artifacts carry the ratified layer function, so
Datum's layer identity survives to the fab. Tracker `qha1.4`.

### Phase 7 — make the requirement enforceable
**Gate in:** Phases 3 and 5 complete.
**Done:** a lane check fails any change introducing a KiCad layer literal outside
`**/import/**` and `**/save_kicad/**`.
**Without this phase the requirement is prose and the leak recurs silently.**
Same lesson as DBV2-R28's ETM reconciliation and the CLAUDE.md prototype-lane
amendment: the paragraph was inert until `scripts/check_file_lane_ownership.py`
changed.

### Parallelism summary

| may run in parallel | must be sequential |
|---|---|
| Phase 0 and Phase 1 | Phase 0 → 2 → 3 → 4 → 5 |
| Phase 6 with 2–5, after 0 | Phases 3 and 5 → Phase 7 |

## 6. Out of scope

- **The 237 text refusals and the 322 padless refusals.** Those concern assets
  that fail to import. This specification concerns assets that import
  SUCCESSFULLY and then must be placed — so it also affects the **3,144 heads
  already installed**, and publishing the enumerated 10,515 would carry the
  defect forward unchanged. No importer improvement reaches it. Tracked at
  `dat-footprint-text-primitive-no-layer-w8r4` and
  `dat-padless-footprint-guard-unratified-2mm5`.
- **The footprint-level dimension object** —
  `dat-footprint-dimension-object-eley`.
- **The schematic editor's layer and annotation model**, which has NOT been
  inspected. `gui-protocol/src/schematic_scene_import/` already appears in the
  boundary list, so the same pattern is expected there and is unmeasured.
  Tracker `qha1.5`.

## 7. What this document does not authorize

No implementation. The catalog-mutation hold stands, PM011 still freezes imported
KiCad conversion, and every phase needs its own PM059 one-task grant. Phases 2–7
are Rust product work and count toward the 80% product-effort floor; this
specification does not.

## 8. Evidence class

Sections 2 and 3 are type and function definitions at cited sites plus grep and
corpus counts.

**One claim was withdrawn on 2026-11-24, the day it was written.** An earlier draft
stated that no product code reads `unassigned_mechanical` and that the artwork loss
is therefore silent. The grep behind it was scoped to `crates/engine/src/` while the
conclusion was stated about the whole product; two product readers exist in `cli`
and `gui-protocol`. Caught by PM-Agent-01 and verified first-hand before correction.
Phase 1 carries the revised premise.

**Standing lesson for anyone extending this specification: a grep's path argument IS
the claim's scope.** Any statement of the form "nothing in Datum does X" requires a
grep over `crates/`, not over one crate.

**What remains UNVERIFIED is behavioural and narrower:** whether the
`native_board_graphics` notice reaches a designer, what a gerber run without
`require_fabrication` shows, and the geometry count withheld in each path. Those
become results only when Phase 1 runs.
