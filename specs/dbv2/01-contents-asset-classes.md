# DBV2 — Stage one — asset classes and generic assets

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** A component as seven separable element classes, generic assets sharing one drawing while never sharing electrical identity, and non-component assets as first-class (DBV2-R26).
>
> **This document GOVERNS.** The element-class decomposition, the generic-asset sharing rule, and the first-class status of non-component assets.
>
> **This document MERELY CITES.** Padstack shape (child 05) and layer identity (child 02); the 145 MB wrapper-collapse consequence it notes is measured in child 06 and decided as H-2 in child 08.
>
> **Upstream.** Child 00 (R26).
> **Downstream.** Children 02, 03 (remaining classes); child 04 (the tables these classes land in).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §3 head, §3.1–§3.3 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 258–486 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

---

## 3. Stage one — contents

What the library must hold. Settled in the design record §3 and design record §3A.

### 3.1 A component is seven things, not one

Conflating them is what produced v1's measured duplication.

```
Part      -> the orderable thing (MPN)
 |- Entity -> schematic-side logical part (gates, refdes prefix)
 |   |- Unit -> electrical interface (pins only, NO graphics)
 |      |- Symbol -> one drawing of that unit (IEC, IEEE, house)
 |- Package -> the physical part
    |- Footprint -> the land pattern
       |- Padstack -> one pad's shape / drill / process stack
```

**Per-kind contents are NORMATIVE and are carried here, not cited into a scratch
file.** The design record is gitignored, so a reader in a clean checkout would find
nothing; this specification therefore states the field inventory itself.

| kind | authored fields this specification requires |
|---|---|
| **Footprint** | identity (id, name, provenance source hash + corpus version, **not** source text) · copper: pads (position, rotation, name/number, layer, → padstack ref) and standalone copper shapes (net ties §9.5 cond. 29, thermal spreaders) · process: mask openings and paste/stencil windows independent of pads · mechanical: non-plated mounting holes. **Board cutouts and milled slots are RESERVED, not required** — §4.13 reserves whether a footprint may carry any board-profile representation at all, so this inventory does not assign them to `Footprint` · keepouts: copper-pour, route, placement with layer span (§3.4) · graphics: silkscreen, fabrication body outline, assembly marks, user documentation · adhesive as process data (§3.5) · courtyard **state** (§3.4) · text anchors: refdes and value position · engineering metadata: package family, package code, body L×W×H, terminal count, pitch, mounting technology, standards basis + IPC density class, 3D model reference + offset/rotation/XYZ scale (§3.8), rights/licence |
| **Padstack** | aperture shape + dimensions (rect, circle, roundrect, obround, polygon §4.12c) · **bore**: `Round { diameter }` or `Slot { diameter, half_span }`, plated flag, `bore_offset` (§4.12b) · layer span (surface, through, blind, front+back) · mask rule · paste rule · thermal relief · antipad · **electrical clearance policy** (§4.12a, distinct from the antipad clearance) |
| **Package** | family · code · body dimensions · height · terminal count · pitch · mounting technology · 3D model + nine-value transform (§3.8) · → footprint(s) |
| **Unit** | pins: number · name(s) + primary name · electrical type (input, output, bidirectional, passive, power in/out, tristate, open-collector, unconnected) · **swap group** · alternate functions |
| **Symbol** | → unit · standard conformance (IEC 60617 / IEEE 315 / house, §8 H-4) · pin placement (position, orientation, stub length) · **pin decorations** (clock, inverted, active-low, edge-triggered, differential) · body graphics (lines, arcs, rects, circles, polygons, fill) · text anchors · grid pitch |
| **Entity** | gates (each → a unit) · refdes prefix · swap groups between gates |
| **Part** | MPN + its basis · manufacturer + its basis · **qualification state** (§4.6) · datasheet · description · value · → Entity · → Package · **pad map (pin ↔ pad)** · **simulation** (§3.7) · parametric values (§4.5) · tags · inheritance from a base part |

**Pin numbering, electrical roles and the pad map belong to Unit and Part, never to a
shared Symbol drawing** (§3.2, R11). Where this table and the design record §3A
disagree, **this table governs.**

#### THE IMPLEMENTED MODEL CONTRADICTS THAT RULE — a misplaced field, not a missing one

**This is the first item in this specification where the stated rule and the code it will
be implemented against directly contradict each other**, and it is DBV2-R11's failure
mode encoded in the type system rather than in a signature script.

| site | what is there |
|---|---|
| `pool/pin.rs:7` | `Pin { uuid, name, direction, swap_group, alternates }` — **no number.** `grep -n number pool/pin.rs` exits 1 |
| `pool/symbol.rs:79` | `SymbolPinAnchor { pin, number: Option<String>, position, style }` — **the number lives on the SYMBOL-side anchor** |
| `import/kicad_library/pins.rs:49-53` | reads the source number, refuses it empty, and uses it **only to mint the pin UUID**: `format!("{identity}:pin:{number}")` |
| `pins.rs:86` | `number: Some(number)` — written to the anchor |

**Why this is structural and not cosmetic.** R11 shares one drawing across many Parts. If
the number travels with the **drawing**, then sharing a drawing shares the numbering, and
2N7000's pin 1 = S cannot coexist with BS107's pin 1 = D (§3.2). The corrections log
already records that collapsing those two swaps source and drain on a board; **the model
as implemented makes that outcome structural rather than accidental.**

**And a second consequence that compounds it:** because the number is interpolated into
the pin UUID at `pins.rs:53`, **pin identity is numbering-derived**. Two differently
numbered devices therefore produce different pin UUIDs and so different Units — which
means R11's *"1 symbol + 1 unit + 99 Parts"* cannot hold for them either. **The numbering
is simultaneously on the wrong object and baked into the identity of the right one.**

**DBV2 REQUIREMENT, with the resolution order stated because two homes are permitted and
one must win.** The pin number lives in **two places and exactly two**, and the resolved
value is defined:

1. the **Unit's `Pin`** carries the **default** number — this is the authority, and it is
   where a reader finds the number absent any binding;
2. a **Part↔Unit binding** may carry an **override** for a Part that re-numbers;
3. **the resolved number is the binding override if present, else the Unit default.** The
   binding wins where it speaks, and silence in a binding is not a value.

**Never a Symbol drawing or its anchor**, and **pin identity must not be derived from the
number** in either location.

**That resolution order is what makes R11 work on the 2N7000/BS107 case** (§3.2): both
Parts share **one drawing and one Unit**, and their opposite source/drain numbering lives
in **two bindings**, not in two Units and not in the drawing. Without the override there
would have to be two Units, which defeats *"1 symbol + 1 unit + 99 Parts"*; without the
Unit default every Part would have to restate every number. §9.5 condition 37 grades the
**resolved** pin-to-pad mapping for both Parts, not the stored value on either object
alone. `SymbolPinAnchor` keeps
position, orientation, length and decoration — the drawing's business — and carries a
reference to a pin whose number it does not own.

**This is the only item in the symbol/unit sweep an implementation cannot route around.**
The others are additions; this one **moves an existing field from one authority to
another**, so an implementation built on the current types satisfies §4.3 and still
violates §3.1.

> **Why the table is here rather than cited.** The design record lives at
> `.datum/scratch/dat-catalog-onboarding-requirements-9lr5/LIBRARY_DATABASE_DBV2_DESIGN.md`
> and `.datum/` is gitignored (`.gitignore:84`), so a reader in a clean checkout would
> find nothing behind a citation. Tracker row `dat-v2-design-untracked-home-786p`
> tracks that burial, and clearing it is an owner action. Two reviewers flagged this
> independently, which is why the contents are **carried** rather than referenced.

**Measured gap this closes:** a usable component requires a Part record binding a
symbol to a footprint with an MPN. **v1 holds zero Part records.**

### 3.2 Generic assets — one DRAWING shared, electrical identity never shared

One glyph per device function, not one per MPN. 99 transistors sharing a glyph are
1 symbol + 1 unit + 99 Parts.

**Measured screening figure:** 17,527 symbols, 5,709 distinct geometry signatures,
2,230 distinct groups — **11,818 signature-duplicate, 67.4%.**

**CORRECTED — that figure is a screening measure, not a redundancy count.** The
signature compares **drawing geometry**. It does **not** compare pin numbering,
electrical type or anchor position, so it identifies **candidates for drawing
reuse** and establishes nothing about interchangeability. An audit comparing the
installed pins inside those signature groups found **434 groups containing 4,260
symbols whose pin assignments or anchor tuples differ.** Collapsing a signature group
to one asset would silently merge electrically different devices.

**The counterexample, verified 2026-11-25 in `Transistor_FET.kicad_sym`:**

| symbol | pin 1 | pin 2 | pin 3 |
|---|---|---|---|
| **2N7000** | **S** (source) | G | **D** (drain) |
| **BS107** | **D** (drain) | G | **S** (source) |

Identical drawing. **Opposite source/drain numbering.** A shared symbol that does not
carry per-Part pin identity puts the drain where the board expects the source — a
defect that passes every geometric check and is only visible when the hardware fails.

**DBV2-R11, restated.** One stored **drawing** per distinct shape. **Pin numbering,
pin electrical roles and the pin→pad map belong to the Part/Unit binding, never to the
shared drawing**, and they survive schematic placement and board transfer unchanged.
A signature group is a **reuse candidate list** requiring per-member electrical
comparison before any asset is collapsed; the 11,818 is the size of the candidate
pool, not a saving.

**Consequence for the 145 MB wrapper collapse (§5.3, H-2):** that collapse is a
*symbol↔unit* 1:1 wrapper question and is unaffected by this correction. **Collapsing
across a signature group is a different operation and is not authorized by R11.**

**A parallel trap in the footprint corpus, same class:** two 1×2 vertical SMD headers
of the same pitch place pin 1 on opposite sides (`Pin1Left` / `Pin1Right`). A
filename- or geometry-derived cohort cannot establish electrical equivalence there
either — which is also why §6.1's 3,492-member parametric cohort cannot serve as an
automatic origin pass.

### 3.3 Non-component assets are first-class — DBV2-R26

A user or company must be able to store logos and branding as library assets in
their own right, **queryable and callable exactly like any other asset.**

**Three kinds, not one** (owner, 2026-11-21):

- **graphic** — board-placed artwork: company branding, certification and listing
  marks (CE, UL, RoHS, FCC), QR and barcodes, date-code and revision stamps.
- **sheet frame** — schematic furniture: title blocks, borders, revision tables,
  drawing notes. **Never placed on a board.**
- **fiducials and test points stay ORDINARY FOOTPRINTS.** They carry copper and
  have a real manufacturing function, so they are not this class.

Horizon carries this class as separate `decals` and `frames` directories; DBV2
carries it as asset kinds under the §4.1 envelope.

**Required elements of a graphic asset**, each a schema obligation:

| element | requirement |
|---|---|
| pads, pins, electrical model, simulation | **none** — absent by kind, not null by accident |
| **target surface** | silkscreen, copper, mask, paste, documentation. A copper logo and a silkscreen logo are **different manufacturing objects**, so the surface is data, not a rendering choice |
| **placement context** | board or sheet (§4.1's envelope field), which is what forbids a sheet frame on a board |
| BOM and position-file exclusion | **BY CONSTRUCTION, not by a flag someone may forget** |
| parameterisable content | date codes, revision strings, serials, QR payloads |
| **its own rights record** | a company logo is owned property and a CE or UL mark carries legal conditions on when it may lawfully be printed |

**Vendor branding does NOT belong in silkscreen by default.** Silkscreen is
fabricated: anything in it prints on every board using the part. Attribution —
vendor, author, licence, library origin — is **metadata**, shown in the library and
in documentation and **never emitted to fabrication.** Where a vendor does place a
mark in silkscreen it must be **its own element with an explicit output flag
defaulting to not-emitted**, so *"use this footprint but do not print their logo"*
is a setting rather than surgery. This links SL-060, already ratified and
unenforced. §4.10 records that the engine already has the enum this needs
(`TextRenderIntent`) and that footprints cannot reach it.

**Measured scope.** 236 corpus files contain no `(pad` token at all (graphics-only:
logos, gauges, panelization artwork); 87 carry pads that are all `np_thru_hole`
(real mounting hardware); sum **323**, one above the 322 refusals, so one member
refuses earlier on a different cause. A further **869** source entries declare
`exclude_from_bom` + `exclude_from_pos_files` and **90** declare `board_only`, so
roughly **1,200** source entries are non-component assets. **Datum holds zero
fiducials today.**

**The refusal is one unratified line.** `crates/engine/src/import/kicad_footprint_library/convert.rs:50`:

```rust
if pads.is_empty() {
    return Err(refusal("no supported physical pads"));
}
```

Introduced in `711e0fc1` (2026-11-13), an agent commit. A case-insensitive search of
`docs/decisions/`, `docs/*.md` and `specs/` for `padless`, `no supported physical
pads` and `without copper` returns **no match**; there is no doctrine comment at the
site and no numbered decision. **The loss is gratuitous:** `pads.rs:33` has already
converted non-plated holes into a separate `mounting_holes` collection, and
`convert.rs:50` then tests only `pads`, finds it empty, and discards the whole asset
*including the mounting holes built one function earlier.* For those assets the
geometry exists in memory at the moment of refusal.

**The claim that removing the guard "recovers the 87 outright" is WITHDRAWN.** It
presented an **unmeasured conversion outcome as certain**: `convert.rs:50` is the *first*
guard those files reach, and later guards remain able to refuse them — the same
first-refusal limitation that makes every yield figure in this document a projection
(§11). **What is measured is the cohort, not the recovery.** How many of the 87 — or of
the **60** that remain after R33's refusal (§9.1) — actually convert is a **catalog-onboarding
measurement requiring a run** (§9.4A).

The **236** require this section's product decision on what a graphics-only asset IS —
which is their real coupling, not a converter bug.

> **R26's bar is the ASSET CLASS, not the cohort count — and taking the cohort as the bar
> contradicts R33.** An earlier accounting row verified R26 by *"322 measured corpus
> candidates install."* **R33 refuses 29 members of that same cohort** — 27
> `np_thru_hole`-only and 2 padless panelization files (§9.1) — so **at most 293 of the
> 322 can install under both rules**, and a bar requiring all 322 is unsatisfiable by
> construction.
>
> **So R26 is graded natively** (§9.4 condition 20): a designer **authors, stores, finds
> and places** an asset with zero copper pads, and a hole-only asset keeps its mounting
> holes. **How many corpus files land in that class is catalog-onboarding arithmetic**,
> reconciled there against R33's refusal, and is not a DBV2 acceptance figure.

