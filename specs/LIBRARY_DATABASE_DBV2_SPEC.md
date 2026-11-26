# Library Database DBV2 — specification

**Status:** DRAFT, unratified. Authorizes no implementation.
**Opened:** 2026-11-24. **Revision 1:** 2026-11-25 (three corrected defects, §12).
**Revision 2:** 2026-11-25 (full annotation pass against the design record, §12.4).
**Revision 3:** 2026-11-25 (import-shape pass: the thirteen refusal families given
specified native shapes; one contradiction and one refuted claim corrected, §12.5).
**Revision 4:** 2026-11-25 (owner review: capture target, net-tie and courtyard
semantics, symbol electrical identity, and the shipment/purchasing/3D reconciliation
applied to the requirements and tests themselves, §12.6; reconciliation §12.7).
**Revision 5:** 2026-11-25 (three design-session findings recovered: the withholding
mechanism, IPC-SM-817A as the adhesive basis, and R31's precedent chain, §12.8).
**Revision 6:** 2026-11-25 (the withholding consequence corrected twice; the real defect
is a safety report keyed on a KiCad layer name that R29 compliance silences, §12.9).
**Revision 7:** 2026-11-25 (exposure narrowed per caller — one caller is immune — and the
severity answered by enumeration: a designer reaches an exposed export unguarded, §12.10).
**Revision 8:** 2026-11-25 (not silent — an unconditional load-time report means the
defect is a downgraded escalation; condition 33 re-aimed and split, §12.11).
**Revision 9:** 2026-11-25 (protection is four states, one of them conditional; §11 gains
the stopping condition — go outward until the conclusion stops changing, §12.12).
**Revision 10:** 2026-11-25 (adhesive geometry preserved not deleted and reclassified
56/25/1; projection authority split in two; re-import test made real, §12.13).
**Revision 11:** 2026-11-25 (the sixth standing rule — grep for a superseded instruction
rather than trusting it was updated; one root found in two artifacts, §12.14).
**Revision 12:** 2026-11-25 (forecast recalculated by destination kind — 92 logos are not
footprints; deposit extent and all five keepout restrictions specified; the payload-only
rebuild rule corrected at source, §12.15).
**Revision 13:** 2026-11-25 (import-tooling contamination removed from the acceptance bar
and §10; six unhomed requirements found by cross-check and given homes, §12.16).
**Revision 14:** 2026-11-25 (the shortfall table withdrawn — it computed a campaign
status from an anchor this document twice disowns; the measurement is kept, §12.17).
**Revision 15:** 2026-11-25 (DBV2-R33 — panelization is not a library asset class; §4.13
narrowed and H-14 reserved; rule 8 — a corpus cannot tell you its model is wrong, §12.18).
**Revision 16:** 2026-11-25 (a predicate difference finds an edge setback datum and a
structured pad-chamfer field nobody had; one mis-aimed correction withdrawn, §12.19).
**Revision 17:** 2026-11-25 (pad chamfer REFUSES rather than silently importing — a
correct refusal had been recorded as silent loss; the census is the enumeration
instrument, and it names three more unspecified pad properties, §12.20).
**Revision 18:** 2026-11-25 (`descr` and `tags` lost on 100% of accepted assets — tags
overwritten with a provenance marker, description homeless; the search vocabulary R1
depends on; the tolerate-and-ignore allowlist is the adopt-axis instrument, §12.21).
**Revision 19:** 2026-11-25 (the pin number lives on the Symbol anchor, not the Unit's
Pin — R11's failure mode in the type system; symbol/unit sweeps complete, §12.22).
**Revision 20:** 2026-11-25 (presence is not content — H-5's datasheet figure corrected to
96.6% non-empty and the symbol→footprint binding found at 79.2%; rule 7 generalised to any
artifact's content after a state claim crossed sessions as fact, §12.23).
**Revision 21:** 2026-11-25 (owner: the datasheet-URL thread is import work — one missing
`datasheet_basis` column was generating it; two clauses narrowed to invariants and rule 10
added, a measurement needs an authority as well as a method, §12.24).
**Revision 22:** 2026-11-25 (owner: the column schema's derivation must be corrected —
every column now states a W/S/E basis with C forbidden; zero columns are corpus-only, 31
were uncited; H-17 narrows to the tier assignment alone, §12.25).
**Revision 23:** 2026-11-25 (CITED means stated at the column, not discoverable elsewhere;
a basis can differ per enum value; the reference backlog was four rows and is closed, so
only the tier remains for the owner, §12.26).
**Revision 24:** 2026-11-25 (rule 7 gains its complement — a claim about an artifact's
size, shape or backlog is a measurement, not an estimate; three instances, one boundary,
§12.27).
**Revision 25:** 2026-11-25 (a figure carries its unit, its predicate and its cohort —
three divergences, three different axes, none of them an error, §12.28).
**Revision 26:** 2026-11-25 (what mutual verification cannot do — every
architecture-changing correction came from outside the reviewing pair; recorded in rule 8
rather than left in messages, §12.29).
**Revision 27:** 2026-11-27 (owner: the resolver-merge instruction withdrawn as
contradicting §3.11; native and import acceptance split into two ordered stages; the
search test given a named must-appear and must-exclude result; eligibility separated from
preference rank, §12.30).
**Owner:** bfadmin.
**Governance status — CLASSIFIED `pending`, owner-decided 2026-11-25.** This document is
**no longer an orphan.** `specs/spec_governance_manifest.json` carries an entry for it
with `class: pending` — the manifest's value for a known orphan awaiting disposition —
and a `remediation` field naming what promotion to `governed` requires.

**The gate PASSES as of 2026-11-27.** Verified standalone with its exit code read:
`scripts/check_spec_governance.py` exits **0** — *596 specs classified: 499 governed, 63
doctrine, 5 pending, 29 historical.* **There is no orphan line.** An earlier version of
this header recorded the gate exiting **1** and naming
`specs/LAYER_IDENTITY_REMAP_SPEC.md`; that draft was classified in commit `f5729ce2` by the
session that owns it, which was **not this session's to clear and is not claimed here.**

**A passing gate does not promote this document.** DBV2 remains **`pending`** — the gate
checks that every spec is *classified*, not that any classification is `governed`.

**`pending` agrees with what this document asserts about itself** — DRAFT, unratified,
authorizing no implementation — and it grants nothing. Promotion to `governed` is an owner
decision requiring the items in the manifest's `remediation` field: DBV2-R2's two budgets
derived under PM051, a review of §4.3's tier assignments (H-17), a producibility check for
every NATIVE condition in §9.4B, and an evidence-traceability route with roadmap
placement.

> **TWO PROMOTION-RULE DISCREPANCIES, FLAGGED FOR THE DECISION OWNER so implementers have
> one rule rather than two.**
>
> 1. **The manifest previously required *"a numbered decision for
>    BoardProfileContribution."* §4.13 now records that question as RESERVED** and H-14 as
>    a reserved product question rather than a pending new-mechanism gate — **no mechanism
>    is specified, so there may be nothing to decide.** Whether the promotion rule still
>    carries that requirement is the owner's call; the manifest now states the conflict
>    instead of asserting one side.
> 2. **The manifest named *"all 34 acceptance conditions."*** There are **39** numbered
>    conditions, a number of them split into N/D identifiers, and **promotion references
>    §9.4B's NATIVE set rather than any count** — a cached count goes stale the moment a
>    condition is split, which it has done twice. Corrected in the manifest, recorded
>    here.
>
> **And one gap that is arithmetic rather than process: conditions 8 and 10 cannot produce
> a pass/fail verdict today.** Both grade against **H-6's** undefined thresholds — R2's
> latency ceiling and throughput floor, and R6's per-asset index budget. **Until those are
> derived, the NATIVE sign-off list is incomplete by arithmetic, not by omission**, and no
> candidate can be fully signed off however well it performs.

**Two earlier statements in this header are superseded and recorded as such.** The first
said the no-orphan rule *"had no enforcement"*, reading
`scripts/check_evidence_traceability.py` — which registers only `research/` and prototype
sources and **is the wrong gate for this requirement**; that claim also appears in the
commit bodies of `b56a3d7c` and `d71fc38b`. The second said the classification *"is not
taken here"*, which was true when written and is now **superseded by the owner's
decision.**

**Note on why the commits landed red:** this gate is **not wired into any git hook**
(`scripts/git-hooks/pre-commit` runs lane ownership, temporary artifacts, delivery
transitions and rustfmt only), so nothing blocked them. The gate was **already red before
the first DBV2 commit** — `specs/LAYER_IDENTITY_REMAP_SPEC.md` is also unclassified and
also on disk — so this file added a second line to an existing failure rather than
causing one. That is an explanation, not an excuse; the standing rule is to leave no gate
red at HEAD.

**Design record:** `.datum/scratch/dat-catalog-onboarding-requirements-9lr5/LIBRARY_DATABASE_DBV2_DESIGN.md`
holds how each decision was reached and the owner's words. Where this file and the
design record disagree, this file is wrong until corrected.

> DBV2 is the redesign of Datum EDA's native engineering library. It defines what
> the library must hold, how assets relate, how designers find and use them, and
> what survives revision, placement and shipment. The specification establishes
> those contents and their data shape first. It then identifies which existing
> storage mechanisms to retain, change or replace. Import tooling follows the
> resulting native model.

**Revision 1 corrects three defects in revision 0**, all three owner-raised and all
three verified by measurement. They are recorded in §12 rather than silently fixed,
because one of them invalidated this document's strongest claim.

---

## 1. Sequence, and what this document is

### 1.1 Design sequence — contents → data shape → architecture

Owner, 2026-11-21, design record decision log line 3247: *"Sequence is contents →
shape → architecture"*, on the ground that *"later stages lose resolution without
the earlier ones fixed."*

- **Stage one, contents** — §3. What the library must hold.
- **Stage two, data shape** — §4. How it is represented and related.
- **Stage three, architecture** — §7, **assessment only.** Which existing storage
  mechanisms to retain, change or replace. §7 reaches no verdict on a structure it
  has not assessed, and silence in §7 is not retention.

### 1.2 Order of execution — specification → implementation → import

Owner, 2026-11-24, restating the principle set 2026-11-22: *"that was the problem
with V1, the importer determined the data shape."* No converter change and no
publication of the pinned corpus precedes this specification. Read-only refusal
**analysis** feeds this spec; converter **code** follows it.

### 1.3 One inherited constraint, which is not a stage-three decision

The governed `specs/SHARED_LIBRARY_ASSET_SPEC.md` forecloses one option in
owner-directed text, three times — §9 preamble (*"SQLite as an index of
authoritative external JSON is not the destination"*), SL-050 (*"It is not an index
over authoritative external library files"*) and §9.0 (*"Native SQLite is
authoritative for library payloads… not an index-only fallback"*).

**What that settles:** the library's payloads are authoritative inside Datum's own
store, not in external files that a store merely indexes. The design record's
files-as-truth passages, and DBV2-R22's structural argument insofar as it rests on
*"one asset, one text file,"* are withdrawn on that ground.

**What it does not settle, and revision 0 wrongly treated as settled:** which of
§9.B's existing relations a redesign carries forward. A governed contract
establishes today's baseline. It cannot by itself decide what a redesign should
keep. That is stage three, and §7 does it per structure.

---

## 2. Requirement accounting — DBV2-R1 through R32

Each requirement is accounted against the brief: the data or designer behavior it
names, where this specification defines it, and how someone can verify it.

Statuses are exact. **DEFINED** — this file specifies the data or behavior and a
verification. **DEFERRED** — not in DBV2, with the reason stated here, not omitted.
**OPEN** — named as a hole in §8 with its decider. A requirement is never recorded
as satisfied by prose that mentions it.

| R | the requirement | data or designer behavior | defined in | verified by | status |
|---|---|---|---|---|---|
| R1 | Maximal capture, then curation | A designer completes an ordinary board without leaving Datum for assets | §9.1, §4.11 | Two staged bars: **interim** ≥10,001 additions (13,145 total); **capture objective** ≥15,001 distinct native footprint identities, with capture / picker visibility / engineering support reported separately | **DEFINED as a staged bar**; the *shipped* count is an output of rework (§8 H-7 CLOSED) |
| R2 | Access speed, MANDATORY | Filter/enumerate latency a human reads as instant; throughput that does not pace an agent | §5.2, §9.2 | Two derived numbers per PM051, then measured cold and warm on the candidate | **OPEN** (§8 H-6) — numbers underived |
| R3 | Minimum stored size at no quality cost | Smallest store preserving full asset fidelity | §5.3 | Per-reduction measured figures; no aggregate target stated | **DEFINED** |
| R4 | Imported-immutable distinct from authored-mutable | Re-import is an ordinary operation, not an impossibility | §4.8 | Re-import of the full corpus into a populated store succeeds without a per-asset repair path | **DEFINED** |
| R5 | The index is disposable, not data | A schema change costs an index rebuild, never a payload migration | §4.9, §4.11 | Every projection dropped and regenerated **from both authoritative inputs — payload and `asset_triage`** — byte-identical, with a graded verdict surviving (§9.3 cond. 15) | **DEFINED** |
| R6 | Stated per-asset index budget | Index cost is a design parameter with a number | §9.3 | Measured bytes per asset against the stated budget | **DEFINED** (budget value OPEN, §8 H-6) |
| R7 | Adding an asset kind is a declaration | A new kind ships without schema surgery | §4.1, §4.3 | Add one kind by declaration only; no ALTER on shared relations | **DEFINED** |
| R8 | Every addressable element carries a stable identity | A designer overrides one element of a placed footprint | §4.2 | Every pad, opening, keepout, hole and drawing addressable by id | **DEFINED** |
| R9 | Element identity stable across rebuilds | An override survives a library rebuild instead of silently reverting | §4.2 | Rebuild twice from source; element ids identical; a board's overrides still resolve | **DEFINED** |
| R10 | Overridable property set declared per element kind | What a placement may override is model-declared, not GUI-decided | §4.2 | The declaration is data; an undeclared override is refused | **DEFINED** |
| R11 | One stored geometry per distinct shape, **electrical identity preserved per Part** | 99 MPNs share one drawing and each keeps its own pin numbering, electrical roles and pad map | §3.2, §4.1 | §9.5 cond. 32 — the 2N7000/BS107 case: shared drawing, opposite pin-1 assignment, both correct on a board | **DEFINED, corrected** — a signature match is a *candidate*, never a redundancy |
| R12 | Pinned is the default posture | A design keeps the revision it was built against until explicitly updated | §4.7 | Open a board after an asset revision lands; geometry unchanged | **DEFINED** |
| R13 | Instance deltas survive an asset update | A designer does not re-place text that was fine before the pads changed | §4.7 | Update an asset; overrides re-apply by element id; orphans reported, never dropped | **DEFINED** (anchoring mode OPEN, §8 H-8) |
| R14 | Schema plasticity | An older Datum reads a newer asset without failing or discarding | §4.9 | Round-trip an asset carrying unknown fields through an older reader; fields preserved | **DEFINED** — conflicts with 17 measured `deny_unknown_fields` (§4.9) |
| R15 | Queryable metadata and geometry in separate tables | Metadata queries do not pay for geometry | §5.2, §4.3 | Non-covering indexed filter, split vs single table | **DEFINED, magnitude corrected to 16.7× — see §12.1** |
| R16 | The BOM is a projection, not an export | A designer gets a BOM, grouped or per-refdes, from the resolved model | §4.6 | Both IPC-2578 encodings produced from one model with no export script | **DEFINED** |
| R17 | Purchasing identity authored or corroborated, never inferred | A Part's manufacturer identity carries the basis it was established on | §4.6 | No field admits a symbol or footprint name as an MPN; candidate names stored where they cannot be mistaken for one | **DEFINED** |
| R18 | Volatile commercial data cached with source and timestamp | A BOM never shows an undated price | §4.6 | Every price/stock/lifecycle row carries source and as-of; BOM states its as-of date | **DEFINED** |
| R19 | Parametric values: four typed shapes with a definition reference | A parametric search filters on real typed values | §4.5 | Logical shape conformance; physical layout OPEN | **DEFINED logically**, physical layout OPEN (§8 H-1) |
| R20 | Lifecycle/preference use the standards' enumerations verbatim | Status and preference are interoperable with PLM/ERP | §4.6 | Every value a legal literal of its enumeration; additions use the standard's `*Other` escape | **DEFERRED** — no substrate (§8 H-5) |
| R21 | Validation against a standard replaces peer approval | A Part is checkable rather than voted on | §4.6 | AASc-009, AASc-010 (IDTA constraints, §4.5) and IPC-2578 required attributes enforced | **DEFERRED** — satisfied vacuously at 0 rows (§8 H-5) |
| R22 | The A/B1/B2 git disposition; stage A is Datum's own lane | Versioning without requiring git | §4.7 | No git dependency anywhere in the library path | **DEFINED**, its files-as-truth premise withdrawn (§1.3) |
| R23 | What a revision records | A designer sees a linear revision list with author and note | §4.7 | Record shape; one lane per asset; no DAG, no delta compression | **DEFINED** |
| R24 | Datum ships its own asset library | Assets reach a user reworked, never in imported form | §6 | Shipped inventory declared separately from the development inventory | **DEFINED** |
| R25 | Origin status is a per-asset pass/fail criterion | Each asset carries a graded origin verdict with its basis | §4.11, §6.1 | Mechanical predicate over retained source while source is retained; the predicate itself is **unratified** (§8 H-10) | **DEFINED**, bar unratified |
| R26 | A footprint with no copper pads is a valid asset class | A designer authors, stores, finds and places an asset with **zero copper pads** | §3.3 | §9.4 cond. 20 — authored zero-copper graphic and hole-only assets. **The corpus cohort count is NOT R26's bar** (§3.3) | **DEFINED** |
| R27 | The rework campaign is one agent, not a swarm | — (process, not library data) | §10 | Not a library requirement | **DEFERRED**, process scope |
| R28 | Visual refinement guides are a dependency of the import refactor | Imported assets take a uniform vintage shaped by the rendering studies | §10, coupling at §4.10 | The coupling is structural, not aesthetic: a footprint cannot express silk minimum feature width because `Primitive::Text` has no stroke width (§4.10) | **DEFERRED to the import unit**, coupling now proven by construction |
| R29 | Inherited layer identity is remapped | Layers carry Datum's own function vocabulary **and no geometry is silently withheld** | §3.6, §4.10 | Zero KiCad layer literals in native assets (vocabulary) **and §9.4 cond. 33 — withholding is observable on every output path** | **DEFINED**, vocabulary source OPEN (§8 H-3) |
| R30 | Adhesive layers removed, assets flagged | Adhesive stops being a drawing layer | §3.5, §4.11 | Vocabulary removed; affected assets flagged for rework | **DEFINED** |
| R31 | Adhesive is a typed process feature | Adhesive is process data, not graphics | §3.5 | Modelled as `process_definition`, absent from layer graphics | **DEFINED** |
| R33 | **Panelization is not a library asset class** | A panel is a separate design scope holding references to boards; mouse bites are panel-level drill+rout; v-score is annotation plus a clearance rule | §3.11 | §9.5 cond. 35 — the 31 `Panelization.pretty` files refuse with a reason naming the absent panel scope, and no native asset carries panel geometry | **DEFINED** (owner-directed, relayed — see §3.11) |
| R32 | The adhesive deposit record carries geometry only | Material and cure are a process-basis selection, never per footprint | §3.5 | Record is exactly `{ uuid, face, center, diameter_nm }` | **DEFINED** |

**Count:** 21 DEFINED, 5 DEFERRED with the reason stated, 6 carrying an OPEN hole
(R1, R2, R6, R13, R19, R29 — two of which are DEFINED apart from one parameter).
Revision 0 left 17 of 32 unmentioned by name; that was the defect, not the count.

**Owner-defined contents that carry no R tag**, specified here and accounted the
same way, because a requirement without a number is still a requirement:

| subject | defined in | verified by |
|---|---|---|
| Keepouts: three restriction kinds, `warning` severity, always surfaced | §3.4 | §9.4 cond. 18 |
| Courtyard derived, and its duplicate layer variants deleted | §3.4, §3.6 | §9.4 cond. 19 |
| Non-component asset class: graphic / sheet frame, target surface, rights record | §3.3 | §9.1 cond. 3, §9.4 cond. 20 |
| Vendor branding never emitted to fabrication by default | §3.3, §4.10 | §9.4 cond. 21 |
| Footprint annotation objects: text field set and a dimension object | §4.10 | §9.4 cond. 22 |
| Fabrication constraints land in typed fields, not glyphs | §3.10 | §9.4 cond. 23, partial (§8 H-11) |
| One per-asset triage record rather than three flags | §4.11 | §9.4 cond. 24 |
| Retention priced per asset group | §4.7 | §9.4 cond. 25 |
| No field is silently dropped on an accepted asset | §3.9 | §9.5 cond. 26 |
| A primitive is dropped; only an asset is refused | §4.11 | §9.5 cond. 27–27 |
| Padstack clearance, bore, polygon land, unnamed land | §4.12 | §9.5 cond. 29 |
| A footprint may contribute board-profile geometry | §4.13 | §9.5 cond. 30 |
| Layer function carries its own output policy, declared once | §3.6 | §9.4 cond. 21, §9.5 cond. 26 |
| Keepout layer span in function and relative position | §3.4 | §9.4 cond. 18 |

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

## 4. Stage two — data shape

### 4.1 One envelope, kinds differ only in queryable columns — DBV2-R7

Every kind shares: `id · kind · name · provenance · rights · placement context ·
geometry blob`. A new kind is a **declaration** of its queryable columns, never
surgery on a shared relation. This one mechanism serves both per-kind columns and
per-category parametric columns, which the design record previously treated as two
problems.

**Ruled out, measured:** typed key-value restricted to numerics. That is the EAV
pattern that cost v1 **446 MB**.

### 4.2 Element identity — DBV2-R8 / R9 / R10

The geometry blob is **opaque to search and transparent to placement.** Its internal
element ids are part of the contract.

- Every pad, process opening, keepout, mounting hole and drawing carries an id. v1
  already assigns these, so this is supported today.
- **Identity is derived from element content, not minted per import.** Rebuild is
  idempotent at **element** level, not merely at asset level.
- The overridable property set is **declared per element kind** — position, size,
  rotation, visibility, layer are overridable; pad geometry, drill and electrical
  type are library-only.

**The failure R9 prevents:** a rebuild that mints fresh ids makes every board that
overrode an element lose its override **silently**. The library improves and designs
quietly revert. This is the one requirement here whose violation is invisible until
a board is already wrong.

**Layer reassignment is a first-class operation, not a property edit.** The owner's
case — a UL94V0 mark pushed from silkscreen to copper with a mask opening over it so
the finish makes it stand out — (1) changes the target layer, (2) **generates
companion geometry**, the mask opening, and (3) moves the element into a different
rule domain: copper clearance, pour keepout, DRC.

### 4.3 Typed metadata tables, one per asset kind

Keyed by `(asset_uuid, revision_digest)`, holding only fields the design record §3B
marked **F** (filtered/compared), **S** (sorted) or **T** (free-text). Typed and
checked; authored dimensions are signed 64-bit nanometres per governed §9.B; no
string-to-number coercion. Design record §3B's rule: *"Everything marked F/S/T becomes a
typed column. Everything else stays in the blob."*

> **PROVENANCE WARNING — the per-field assignments below are UNRATIFIED PROPOSALS, and
> they are the gate on the one mandatory requirement.** Established 2026-11-25: the owner
> ratified §3B's **structure only** — *"broken down by each element's taxonomy, not one
> flat list"* — and **not one** of its individual F / S / T / blob assignments. Every
> assignment is a steward proposal, none carries a cited basis, and none has been
> reviewed.
>
> Worse, they were derived from **what fields the data contains**, not from **what a
> designer filters on** — no designer-workflow derivation was performed. §3B states of
> itself that this list *is* the column schema and therefore the gate on DBV2-R2, and
> DBV2-R2 is the requirement the owner called mandatory. **So the gate on the mandatory
> requirement is inherited, unreviewed, and derived from the wrong question.** An earlier
> revision of this specification adopted it *"verbatim"* and quoted it as *"the rule,"*
> which propagated all three properties without marking any of them.
>
> **The table below is a starting point for review, not a settled schema** (§8 H-17). Its
> *shape* — one typed table per kind, columns for finding and payload for using — is
> sound and independently argued in §4.1 and in the three-tier split below. What is
> unratified is which specific field sits in which tier.

#### Every column carries a BASIS, and neither "the corpus has this field" nor "a benchmark needs it" is one

**Owner-directed 2026-11-25: *"this must be corrected."*** The original derivation of this
schema (design record §3B, 2026-11-21) was performed by **reading the corpus and asking
which fields it contained** — which is the question §11's rule 8 forbids, and the reason
H-17 marks these assignments unratified. **Making the basis an explicit value is the
correction**, because an uncited column that happens to be right is indistinguishable from
a corpus-derived one by reading it, and that indistinguishability was the whole defect.

| code | basis | status |
|---|---|---|
| **W** | a named designer workflow — a designer filters, sorts or searches on it | legitimate |
| **S** | a published standard defines it | legitimate |
| **E** | a Datum engine requirement — dedup, integrity, migration, DRC, or a ratified predicate | legitimate |
| **C** | **the corpus has this field** | **FORBIDDEN.** This is the V1 failure mode: the importer determining the data shape. **No column in this specification may carry C as its basis**, and a column reducible to C alone is a defect to remove or re-derive |
| **B** | **a benchmark or measurement needs this field** | **FORBIDDEN.** A measurement apparatus cannot justify a column any more than a corpus can. **Worked example — declined:** condition 9N reproduces §5.2's prototype benchmark, whose SQL selects `drilled`; **`drilled` was NOT added to `footprint_meta`** to make the historical query re-runnable verbatim. What carries across a schema change is the **shape** of a comparison — an index-only lookup against a row fetch at one scale — not its column list, which is why 9N asserts **query plans** instead. A column reducible to B alone is the same defect as one reducible to C |

> **TWO FORBIDDEN CODES, ONE ROOT — and the general form is not about import at all.**
> The owner's rule was *"the data from the import is not forming the shape of the data."*
> **Three instances, three different sources:** V1, where the **importer** determined the
> shape; design record §3B, where the **corpus** determined which columns exist (the defect
> this vocabulary corrects); and condition 9N, where reproducing a **benchmark** would have
> added one. **The unifying rule is that nothing downstream of the schema gets to add to
> it** — not an importer, not a corpus, not a measurement. W, S and E are the three
> legitimate bases precisely because each is **upstream**: a designer's workflow, a
> published standard, an engine requirement.
>
> **This is deliberately placed AT THE REGISTER rather than in prose**, because it must
> fire at the moment someone is assigning a basis to a new column. *It was first recorded in
> §12.41's revision note, where a reader had to already know it was there — which is exactly
> the "discoverable, not cited" failure this section defines, committed by this section's
> own author.*
>
> **Unaudited, and stated rather than assumed: no pass has checked whether any CURRENT §4.3
> column rests on a benchmark basis.** H-17's audit examined W/S/E/C assignment, and a
> benchmark basis would most plausibly have been recorded as **E** or left uncited, so
> finding one needs a different pass than the one run. **Adding B to the register does not
> establish that no column already carries it.**

**Two refinements to the vocabulary, both from applying it.**

**CITED means the basis is stated or section-referenced AT THE COLUMN.** A basis a reader
must go find elsewhere in this document is **discoverable, not cited** — and the defect
this audit corrects is that *an uncited column is indistinguishable from a corpus-derived
one by reading it*, **a property that does not improve because the justification sits
three sections away.** If "cited" meant "the basis exists somewhere in the artifact" then
nearly everything would qualify and the vocabulary would do no work.

**A basis can differ PER ENUM VALUE, not only per column.** `mounting_technology` is **W**
for the filter a designer applies and **E** for `non_component` specifically, which exists
because §3.3 requires the asset class and not because anyone filters on it. The same
applies to `courtyard_state`, whose four values were added for different reasons (below).
**Any CHECK-constrained column whose values were introduced separately needs this
granularity**, and a single code for such a column hides exactly the kind of unexamined
addition this audit exists to find.

**Audited column by column, 2026-11-25: zero columns are C-only.** Every one reconstructs
to W, S or E. **The defect was never that the schema is corpus-shaped — it is that two
thirds of it was UNCITED**, and the pattern is diagnostic: every column whose basis was
already stated in this document was added during the last two days' audits, under pressure
to justify itself; every uncited column came from the original §3B derivation. The later
assignments state their reason because they were made to; the earlier ones are defensible
by reconstruction and were not.

**`footprint_meta`**

| column | type | access | basis |
|---|---|---|---|
| name | TEXT | T, S | **W** — the primary identifier a designer searches |
| package_family, package_code | TEXT | F, S | **W/S** — a designer filters by package; IPC-7351 defines the code vocabulary |
| terminal_count | INTEGER | F, S | **W/S** — "8-pin" is a designer filter; encoded in IPC-7351 land-pattern naming |
| pitch_nm | INTEGER | F, S | **W/S** — the primary IC selector; IPC-7351 |
| mounting_technology | TEXT CHECK in (smd, through_hole, mixed, non_component) | F | **W** — the most basic filter a designer applies; `non_component` is required by §3.3 (**E**) |
| body_length_nm, body_width_nm, body_height_nm | INTEGER | F, S | **E/W** — **courtyard derivation requires them as input** (§3.4, H-12); a designer filters on fit |
| standards_basis, density_class | TEXT | F | **S** — IPC-7351 density levels. **Basis legitimate, content EMPTY on all 97,567 assets** — see below |
| has_3d_model | INTEGER CHECK in (0,1) | F | **W** — a designer filters for assets usable in mechanical checks |
| pad_count | INTEGER | F, S | **E/W** — distinct from `terminal_count`: §3.3's padless class requires `pad_count` 0 to be expressible |
| layer_count_required | INTEGER | F | **E/W** — constrains board stackup; a designer on a 2-layer board filters out parts needing 4 |
| rights_class | TEXT | F | **E** — §6.1 and SL-060: shipment cannot be graded without it |
| origin_status, origin_basis | TEXT | F (§6.1) | **E** — DBV2-R25's per-asset predicate; gates shipment (§9.3 cond. 17) |
| courtyard_state | TEXT CHECK in (waived, inherited, derived_verified, unresolved) | F (§3.4) | **E per value, and they differ**: `waived` **E** — 205 source assets declare `allow_missing_courtyard` and DRC must not fabricate a clearance over an author's waiver; `inherited` **E** — authored contour retained pending verification; `derived_verified` **S** — IPC-7351 density-class derivation; `unresolved` **E** — DRC must be able to report *unknown* distinguishably. §9.4 cond. 31 grades per state |
| library_family | TEXT | **T, F, S** | **W** — the source's grouping (`Connector_IDC`, `Connector_PinHeader`, …). **Measured: without it, a designer's most natural query returns 0 of 15,416; with it, 326** (§9.5 cond. 36). It is where the word `connector` actually lives |
| description | TEXT | **T** (§3.9) | **W** — without it the library is searchable by filename only |
| tags | TEXT[] or a joined child relation | **F, T** (§3.9) | **W** — the vocabulary a designer types; must not be overwritten with a provenance marker |
| provenance_source_hash | TEXT | F, exact lookup only | **E** — §6.2's refusal suppression keys on it; migration identity |

> **A legitimate basis with no content is a DIFFERENT defect from a missing basis.**
> `standards_basis` and `density_class` carry basis **S** (IPC-7351) and are measured
> **empty on all 97,567 assets**; `symbol_meta.style_profile_assertions` carries basis
> **S** (H-4) and is empty on all 17,527 symbols. §11's presence-is-not-content rule
> applies: **these read as healthy columns and are not.** They are marked
> **S-but-unpopulated**, and §3.9's converter measurement explains why — `convert.rs:79-84`
> sets `standards_basis` and `ipc_basis` to `None`.

**`symbol_meta`** — name (T,S); unit_ref (F); standard_conformance (F); pin_count
(F,S); grid_pitch_conformant (F); style_profile_assertions (F, §8 H-4);
**description (T)** and **keywords (F,T)** from the source `Description` and
`ki_keywords` properties — **non-empty** on 98.5% and 98.4% of 22,583 source symbols, and
**already carried into the payload today but not queryable** (§3.9);
**datasheet (F, exact lookup)** from `Datasheet`, **non-empty on 96.6%**;
**footprint_filters (F)** from `ki_fp_filters` (95.0%); and **source_footprint_ref (F)**
from the `Footprint` property, **non-empty on only 79.2%** — the source's own
symbol→footprint binding and the weakest of the five, which matters because v1 holds zero
Part records to carry that binding instead. *All five figures are **non-empty** counts;
all five properties are **present** at or near 100%, and presence is not content (§11).*

**`unit_meta`** — name (T,S); pin_count (F,S); **pin numbers live here, on the Unit's
`Pin`, never on a Symbol anchor** (§3.1); **electrical-type histogram** —
counts, not booleans, per type (input, output, bidirectional, passive, power in/out,
tristate, open-collector, unconnected) (F); **`swap_group_count` (F)** and
**`has_alternate_functions` (F)**, because pin swapping and alternate-function
selection are designer operations and a designer must be able to find the units that
support them. The swap groups and alternate-function lists themselves are **structured
payload** (below), not a blob.

**`part_meta`** — mpn (T,F,S); mpn_basis (F, §4.6); manufacturer (F,S);
manufacturer_basis (F); **datasheet_basis (F, §4.6)** — the third basis column, absent
until revision 21 while the other two existed, which is the asymmetry that kept
generating an importer conversation inside this document (§12.24); description (T); value (T,F,S); entity_ref, package_ref (F);
tags (F); lifecycle_phase (F, §4.6); **qualification_state (F, §4.6) and
preference_rank (F, S — §4.6)**, the two being separate questions and the normative
definitions being:

> **`qualification_state`** — eligibility. `TEXT CHECK in (approved, candidate,
> disqualified, unqualified, conditional, obsolete, unrecognized)`. **Seven native values,
> not four**, because the external vocabulary has ten and a four-value column cannot
> receive them without silently discarding a distinction.
>
> **`preference_rank`** — `INTEGER`, nullable, **1 = first choice**, ascending, no implied
> maximum, **and no default.** Null means *unranked*, and **unranked sorts AFTER every
> explicit rank**, not before. Rank is **meaningless on an ineligible Part** and is never
> read before eligibility (§4.6). **Authored only: an import populates it solely where it
> is null.**
>
> **`deprecated_preference`** — `INTEGER CHECK in (0,1)`, default 0. Set by
> `Nonpreferred`. **Tiebreak and last-resort sort key, never a rank value** (§4.6).
>
> **`qualification_condition`** — **required when `qualification_state` is `conditional`**
> and null otherwise, and **NOT free text**, because two readers must evaluate the same
> condition identically or the BOM is not reproducible.
>
> **Supported representation: a typed predicate over design-resolvable facts** —
> `{ subject, comparison, value, unit }`, where `subject` names a fact the resolved
> `DesignModel` can answer, `comparison` is one of `>= | <= | == | in`, and a numeric
> `value` carries its `unit` in the same exact form as every other authored dimension
> (signed 64-bit nanometres, §9.B). **The minimum-layer-count fixture is the reference
> case:** `{ subject: board.copper_layer_count, comparison: ">=", value: 4 }` — a count,
> so unitless. **An unsupported subject makes the condition NOT EVALUABLE** (§4.6), which
> is fail-closed rather than permissive, and the supported subject list grows by
> specification rather than by an importer's guess.
>
> A free-text note may accompany the predicate for a human reader; **it is never the
> thing evaluated.**
>
> **Mapping from IPC-2578 `globalManufacturerPartStatusCode`, all ten values accounted
> for:**
>
> | external | native | note |
> |---|---|---|
> | `Approved` | `approved` | eligible |
> | `Conditional` | **`conditional`** | eligible **only against a recorded condition**; it is not `approved` and must not be collapsed into it |
> | `UnderQualification` | `candidate` | not eligible yet |
> | `Unqualified` | `unqualified` | not eligible |
> | **`QualityHold`** | **`unqualified`**, with the external literal retained in the basis | **not eligible.** A hold is a *temporary* ineligibility, and the distinction between temporary and permanent is preserved in `qualification_state_basis` rather than in the state — a Part on hold must never appear as an alternate while the hold stands |
> | `Disqualified` | `disqualified` | not eligible, permanently |
> | `Obsolete` | `obsolete` | not eligible for new designs; the standard's own note records that *"Obsolete is an enumeration value in a standard, not a Datum concept"* |
> | `Nonpreferred` | `approved` + **`deprecated_preference = true`** | eligible but deprecated. **It sets a FLAG, not a rank** — "a high rank" is unspecifiable on an unbounded scale, and an import must never overwrite an authored `preference_rank` (§4.6). Conflating this with ineligibility would wrongly exclude a usable part |
> | `Conditional` → `conditional` | **requires `qualification_condition`** | see §4.6: eligible in a qualifying design, excluded-with-reason in a non-qualifying one, not eligible when the condition cannot be evaluated |
> | `Reference` | `unqualified` | not an orderable choice |
> | `Other` | **`unrecognized`** | see below |
>
> **`qualification_state_basis` is NOT a projection and does not rebuild from a payload.**
> It is a **triage criterion in `asset_triage`** (§4.11) under criterion
> `qualification`, so it has the same two-authoritative-input treatment as the `origin`
> verdict (§4.9): the column on `part_meta` is its rebuildable projection, and
> **`asset_triage` is the authority.** §9.3 condition 15 therefore covers it — a basis
> recorded against an unchanged Part survives dropping and regenerating every projection,
> and a payload-only rebuild that loses it **fails**.
>
> **An unrecognized or absent external value maps to `unrecognized`, which is NOT
> eligible.** It is not `candidate`, not `unqualified` and never `approved`: the import
> must not guess, and **the fail-closed direction is the one that keeps an unknown part off
> a BOM.** The external literal is retained verbatim in `qualification_state_basis` so the
> mapping is auditable and a later vocabulary addition is a remap rather than a
> re-import. has_simulation_model (F, §3.7); has_node_map (F); has_pad_map (F);
**base_part_ref (F)** — the Part this one inherits from, null when none. Inheritance is
a reference, so it is a column; the inherited field set is resolved, not stored
duplicated.

**`package_meta`** — family, code (F,S); body dims (F,S); terminal_count (F,S);
pitch_nm (F,S); mounting_technology (F); has_3d_model (F); **description (T) and tags
(F,T)** on the same grounds as `footprint_meta` (§3.9).

**`padstack_meta`** — shape_kind (F); plated (F); layer_span (F);
drill_diameter_nm (F); principal dimensions (F). These exist for dedup (§5.3) as
much as for query.

**`entity_meta`** — refdes_prefix (F); gate_count (F); **`has_gate_swap` (F)** —
whether any swap group exists between gates. The gate swap groups themselves are
structured payload.

#### Basis register for the other six kinds

Transcribed from the same audit. **Every row is W, S or E; none is C.** Where a column's
basis is contested it is marked, because a disputed basis is still a stated one.

| kind | column | basis |
|---|---|---|
| **symbol** | name | **W** — the identifier a designer types when they know the part |
| | unit_ref | **E** — the symbol→unit relation; integrity |
| | standard_conformance | **S** — IEC 60617 / IEEE 315 / house (§8 H-4) |
| | pin_count | **W** — pin count is a primary symbol filter and a sanity check against the unit |
| | grid_pitch_conformant | **S/W** — schematic grid convention; a designer filters conformant symbols |
| | style_profile_assertions | **S** (H-4) — **S-but-unpopulated**, empty on all 17,527 symbols |
| | description, keywords | **W** — §3.9's search vocabulary |
| | datasheet | **W** — a designer opens it. Its *sourcing* is import-unit work (§12.24) |
| | footprint_filters | **E** — constrains which footprints may legally bind |
| | source_footprint_ref | **E** — the symbol→footprint binding; v1 holds zero Part records to carry it instead |
| **unit** | name, pin_count | **W** — a designer selects a unit by name and by how many pins it exposes |
| | pin number (on the Unit's `Pin`) | **E** — §3.1's identity authority; R11 fails without it |
| | electrical-type histogram | **W** — a designer filters units by power / tristate / open-collector presence |
| | swap_group_count, has_alternate_functions | **W** — pin swapping and alternate-function selection are designer operations |
| **part** | mpn, manufacturer | **S/E** — IPC-2578 `itemIdentifier` / `manufacturerPartIdentifier`; R17 |
| | mpn_basis, manufacturer_basis, datasheet_basis | **E** — R17 requires identity to carry how it was established |
| | description, value, tags | **W** — §3.9's search vocabulary at the Part layer; `value` is what a designer reads on a schematic |
| | entity_ref, package_ref | **E** — integrity |
| | lifecycle_phase | **S** — IPC-2578 `globalLlifeCyclePhaseCode` (R20) |
| | qualification_state | **S/E** — IPC-2578 **`globalManufacturerPartStatusCode`** ::= Approved \| QualityHold \| UnderQualification \| Unqualified \| Disqualified \| Obsolete \| Nonpreferred \| Conditional \| Reference \| Other. **This is ELIGIBILITY.** Corrected from `globalPreferredStatusCode` in revision 27, which is a different code (§4.6) |
| | preference_rank | **S** — IPC-2578 `globalPreferredStatusCode`, **1 = first choice**. **This is PREFERENCE, and it is a separate column because it is a separate question**: rank orders eligible alternatives and **can never confer eligibility** (§4.6) |
| | has_simulation_model, has_node_map, has_pad_map | **W** — a designer filters for parts that simulate or are placeable |
| | base_part_ref | **E** — inheritance resolution |
| **package** | family, code, body dims, terminal_count, pitch_nm, mounting_technology, has_3d_model | **W/S** — as `footprint_meta`, same grounds |
| | description, tags | **W** — §3.9 |
| **padstack** | shape_kind, plated, drill_diameter_nm, principal dimensions | **E** — **deduplication (§5.3) and process queries** are the engine uses. The **771** figure is **distinct signatures across 56,225 assets measured with IDs IGNORED** — i.e. **sharing CANDIDATES**, and the measurement does **not** establish that 771 assets could replace all 56,225, which would require confirming reference behaviour (§5.3) |
| | layer_span | **E/S** — dedup, and the drill/span vocabulary is standard |
| **entity** | refdes_prefix | **S/W** — IPC-2578 `referenceDesignatorName`; a designer sorts by it |
| | gate_count, has_gate_swap | **W** — gate selection and swapping are designer operations |

**What this audit settles and what it leaves open.** It settles that **no column's only
defensible basis is the corpus** — the schema is not corpus-derived in substance, whatever
its derivation history. **And every column is now CITED at the column** in the strict sense
above: the basis register and the `footprint_meta` table state a reason or a section
reference on every row, so there is no *discoverable-but-uncited* residue left to close.

**It does NOT settle the tier assignment.** Whether a given column belongs in **F**, **S**,
**T** or in structured payload is a question about *what a designer actually does*, and
this audit reconstructed *why a column exists* rather than measuring *how it is used*.

**So the remaining work splits cleanly, and only one half is the owner's:**

| remaining question | whose | state |
|---|---|---|
| does each column have a stated basis at the column? | spec author | **CLOSED** — every row, revision 22 and 23 |
| is each column's basis the right one? | spec author, with review | **open, disputable row by row** — four rows were read differently between two sessions and three of those readings changed (§12.26) |
| does a designer actually filter / sort / free-text search on it — i.e. the TIER? | **owner** | **OPEN — this is H-17's remaining half and the gate on R2** |

**The owner's attention is needed on the third row only.** The first is done, and the
second is a review that does not require him.

#### Not-a-column is TWO categories, not one

**This distinction is required, and conflating it was a defect.** An earlier revision
declared *"all footprint geometry (pads, graphics, keepouts, openings)"* to be blob —
which contradicts §3.4 and §3.5, where keepouts carry a restriction-kind set and a layer
span, and where adhesive deposits, mask openings, stencil windows and mounting holes are
**typed process features** with named fields. "Not projected as a queryable column" does
not mean "opaque."

**STRUCTURED PAYLOAD — typed, named fields inside the payload; not a queryable column,
not opaque:**

- footprint process features: `pour_keepouts` (with restriction kinds and layer span,
  §3.4), `mask_openings`, `stencil_windows`, `mounting_holes`, adhesive deposits
  (§3.5). **Board-profile contributions are NOT listed as required payload** — §4.13
  reserves whether a footprint may carry such a representation, and an inventory that
  requires one pre-empts that reservation. If the reserved decision ever authorizes one,
  it enters here;
- footprint annotation: text with its full field set and dimension objects (§4.10), and
  refdes/value text anchors;
- courtyard contour when `courtyard_state` is `inherited` (§3.4);
- unit pin list: number, names, electrical type, **swap group**, alternate functions;
- symbol pin placement, pin decorations, text anchors, grid pitch;
- Part pad map and node map (§3.7), and parametric values (§4.5).

**OPAQUE GEOMETRY — a blob that search never parses:** pad and copper shape outlines,
silkscreen/fabrication/assembly/user-documentation primitive geometry, and symbol body
graphics.

**The rule:** a column is for finding an asset; structured payload is for using one;
opaque geometry is for drawing one. **Anything a designer operates on by name — a swap
group, a keepout's restriction set, a deposit's diameter — is structured payload at
minimum, never opaque**, because an operation cannot address what the model does not
name. Everything not listed as a column in this section stays in the payload; what this
section now also states is **which parts of that payload are typed.**

### 4.4 Index shape is part of the schema, not a tuning detail

**This is new in revision 1 and it is the lesson of §12.1.** The measured 228×
improvement attributed to the table split was the **composite covering index**. A
schema that specifies tables without specifying their indexes has not specified its
query performance.

Therefore every queryable field combination this specification claims is fast
carries a **named index** in the schema, and §9.2 measures the claim against the
index, not against the table layout. Required minimum, measured in §5.2:

- `(mounting_technology, pad_count)` on `footprint_meta` — composite
- `(package_family, package_code)` on `footprint_meta` and `package_meta`
- `(name)` on each `*_meta` for prefix and LIKE search
- `(mpn)`, `(manufacturer)` on `part_meta`
- `(shape_kind, drill_diameter_nm)` on `padstack_meta`

### 4.5 Parametric values — DBV2-R19

Logical shape is settled: one of **measured / ranged / enumerated / textual**, each
carrying a `definitionSource`-equivalent pointer to the authority defining its
permitted values, and measured/ranged values carrying a unit. Basis: IPC-2578 §20
and `LevelType` (min/nom/typ/max as four independent booleans).

**Provenance, narrowed 2026-11-25 — this is a SECONDARY encoding and the spec now says
so.** `LevelType`, `DataSpecificationIec61360` and the `AASc-` constraints are read from
**IDTA's AAS Part 1 Metamodel 3.0.1** (`source/IDTA-01001-3-0-1-AAS-Part1-Metamodel.txt`,
full text held), which **re-specifies** the IEC 61360 data specification. IEC 61360
itself is held only as a **2-page introduction excerpt, reference only**, and no licence
for IEC's own text is held. The note states it directly: *"Constraint identifiers
prefixed `AASc-` are IDTA's, not IEC's."*

**So this specification's basis for R19's value shape and R21's checks is the IDTA
encoding, normative-grade for the data shape but not IEC 61360-1/-2 itself.** Where this
document says "IEC 61360" it means that encoding. **This is the same over-attribution
class as the IPC-SM-817A narrowing (§12.14)** — citing a standard when what was read is
a document *about* it — and it was found by sweeping the other standards notes for the
same defect rather than waiting to be told. IPC-2578 and the Gerber X2 specification are
**full text held** and carry no such caveat.

**Physical layout is OPEN (§8 H-1) and the governed key-value `properties` relation
holds these in the interim.** Measured reason it cannot be settled now, re-verified
2026-11-25: the store holds **13 distinct property keys across 576,473 rows and zero
rows carrying a unit**, and **not one of the 13 is a parametric engineering key.**
They are `uuid`, `schema_version`, `name` (97,567 each), four padstack policy flags
(`plated`, `paste_policy`, `mask_policy`, `layer_span`, 56,225 each), three symbol
references (`unit`, `manufacturer`, `default_refdes_prefix`, 17,527 each),
`package` and `mounting_type` (3,144 each) and `drill_nm` (3 rows). There is no
parametric population to lay out — not a sparse one, none.

### 4.6 Purchasing, BOM and commercial data — DBV2-R16 / R17 / R18 / R20 / R21

**The BOM is a projection.** CLAUDE.md's one-model law already makes manufacturing
a projection over the resolved model. It is not a script that writes a CSV and not a
separate authority, and it must produce **both** legal IPC-2578 encodings — grouped,
and one row per reference designator.

**A BOM line joins THREE sources, not one**, and the distinction decides what the
import can and cannot deliver:

| BOM column | source | available from import? |
|---|---|---|
| refdes, quantity, DNP/fitted | **the design** | n/a |
| value, description, footprint, datasheet | **library, imported** | **YES** |
| MPN, manufacturer, approved alternates | **library, AUTHORED or corroborated** | **NO** — fields unpopulated; names are candidates only |
| price, stock, lifecycle, compliance | **a live feed** (Octopart-class) | **NEVER stored as library data** |

**Consequence, and it is a source-data condition rather than an importer defect:**
the imported library can project a **generic** BOM, of the kind a prototype shop
substitutes from. A **purchasable** BOM additionally requires authored or
corroborated purchasing identity. No amount of import work produces the third row.

**Purchasing identity never infers.** No field admits a symbol or footprint name as
an MPN. A Part's manufacturer identity enters **only** by authoring or by
corroborated lookup, and `mpn_basis` / `manufacturer_basis` / **`datasheet_basis`** carry
**how** each was established. **All three identity-bearing fields carry a basis; a value
without one is unwritable, and `derived` is not `authored`.** Part-like names are stored as candidates in a field that cannot be
mistaken for an MPN.

**This is what the Entity layer is for, independent of Horizon.** An Entity is the
function ("10k 0603 1%"); the Parts beneath it are specific MPNs from different
manufacturers.

**But sharing an Entity does NOT make a Part an approved alternate.** And the standard
separates two questions this specification had conflated:

| question | column | IPC-2578 basis |
|---|---|---|
| **is this Part ELIGIBLE?** | `qualification_state` | **`globalManufacturerPartStatusCode`** — Approved, QualityHold, UnderQualification, Unqualified, **Disqualified**, Obsolete, Nonpreferred, Conditional, Reference, Other |
| **among eligible Parts, which is PREFERRED?** | `preference_rank` | `globalPreferredStatusCode` — a ranking, **1 = first choice** |

**CORRECTED in revision 27:** the basis register cited `globalPreferredStatusCode` as the
basis for `qualification_state`. That is the wrong code — `Approved` and `Disqualified` are
values of `globalManufacturerPartStatusCode`, while `globalPreferredStatusCode` ranks
choices. Conflating them makes a ranking look like an authorization.

**The ordering is mandatory and it is one-way: ELIGIBILITY FIRST, THEN PREFERENCE AMONG
THE ELIGIBLE.** A BOM line lists as an approved alternate only a Part whose
`qualification_state` admits it; `preference_rank` then orders those. **A high preference
rank must never promote a disqualified Part** — rank is meaningless on an ineligible one,
and an implementation that sorts by rank and takes the top entry is how a banned part
reaches a purchase order. A disqualified Part remains in the library and never appears as
an alternate.

#### `conditional` — what the BOM does, in both directions

**A `conditional` Part is eligible only against a recorded condition, and the BOM must
decide per design rather than per Part.** Saying *"only `approved` may appear"* would
discard the state; saying `conditional` is simply eligible would hide the condition.

- **`qualification_condition`** records **what must hold**, and it is the **typed
  predicate defined in §4.3** — `{ subject, comparison, value, unit }` over
  design-resolvable facts — **not free text.** Required when `qualification_state` is
  `conditional`. The reference fixture is the minimum layer count:
  `{ board.copper_layer_count, ">=", 4 }`. An unsupported `subject` makes the condition
  **not evaluable**, which is fail-closed.
- **In a QUALIFYING design** the Part appears **as an approved alternate**, ranked among
  the eligible by `preference_rank`, and the BOM line **carries the satisfied condition**
  so a reader can see why it is admissible.
- **In a NON-QUALIFYING design** the Part is **absent from the alternates** and appears in
  the BOM's **excluded set with the unmet condition named.** Silent omission is not
  acceptable: a designer must be able to tell *"no such part"* from *"that part needs a
  4-layer board and yours has 2."*
- **When the condition cannot be EVALUATED** against the design — unresolvable, or
  recorded in terms the model cannot interpret — the Part is **not eligible** and the BOM
  records *"condition not evaluable"*. **Fail-closed**, consistent with `unrecognized`: an
  unevaluated condition is never treated as satisfied.
- **A satisfied condition confers eligibility, never preference.** It does not promote the
  Part above an unconditionally approved one; rank alone orders the eligible set.

#### `Nonpreferred` — how an external value populates rank without overwriting one

**An external status must never silently overwrite an authored preference, and "a high
rank" is not a specifiable value on an unbounded scale.** So:

- `preference_rank` is **authored**. An import **populates it only where it is null.**
- `Nonpreferred` with **no** authored rank maps to `qualification_state = approved` plus
  **`deprecated_preference = true`**, a boolean flag — **not** a magic rank number.
- `Nonpreferred` with an **authored rank present** leaves the rank **untouched** and sets
  the same flag. **The explicit rank wins; the external value is additive.**
- **Ordering among the eligible is: authored `preference_rank` ascending, with
  `deprecated_preference` as the tiebreak and as a last-resort sort key for unranked
  Parts.** A deprecated Part never outranks a non-deprecated one at the same rank, and a
  null rank sorts after every explicit rank rather than before it.
- The external literal is retained in `qualification_state_basis` either way, so the
  mapping stays auditable (§4.3).

**And R17 governs EVIDENCE, not string shape.** A rejection rule keyed on *"the MPN
equals a symbol name"* is the wrong test in both directions: it refuses a legitimate
MPN that happens to match a symbol name, and it admits an invented string that
matches nothing. The rule is: **an identity is accepted when it carries independent
corroborating evidence and refused when it rests on inference, whatever the string
looks like.**

**Two populations, two rules, not to be conflated:** the *imported* corpus has an
empty purchasing substrate (§8 H-5), which is a source-data condition; a *newly
authored* Part is subject to first-write validation. Whether first-write validation
blocks the write or records a finding is **OPEN** (§8 H-15) — and the earlier text
marking it both "deferred" and "open" was a contradiction, now resolved to OPEN.

**Volatile commercial data is never library data.** Price, stock and lifecycle are
cached per Part with the source and the time they were true. Any BOM showing them
states its as-of date. An undated price on a BOM is wrong in a way that costs money.

**Standards conformance tests shape, not truth.** A record can be fully conformant
to IPC-2578 and IEC 61360 and name a manufacturer part that does not exist. R21's
checks therefore never satisfy R17.

**R20 and R21 are DEFERRED, with the measurement that forces it, stated to the limit
of what was measured.** What is measured is **field population**: the `manufacturer`
property carries one distinct value across all 17,527 symbols and that value is the
empty string (re-verified 2026-11-25); in the source corpus 1 MPN and 4 Manufacturer
values are non-empty of 22,583 declarations; AASc-009 is satisfied vacuously at
**0 of 576,473** rows. So the *typed* substrate these requirements check is empty.

**What is NOT established — and the design record withdrew this overstatement
once already, so this specification does not repeat it:** that the corpus lacks part
identity. **Part-like names are a second, unmeasured channel.** They are retained as
lookup **candidates** under R17 and never promoted, because a name establishes
neither manufacturer nor orderability — `STM32F103C8Tx` carries a placeholder `x`
and is not orderable, and `2N3904` and `BAV99` are second-sourced by many
manufacturers. §8 H-5.

### 4.7 Revision, instance deltas and the git disposition — DBV2-R12 / R13 / R22 / R23

**A placed component is a reference plus a delta**, and the delta lives in the
design, not the library. This is a third category alongside imported-immutable and
authored-mutable.

**DBV2-R23 — a revision records:** asset id; revision label (`Rev_A`, sequential per
asset); content digest; timestamp; local author string, which is **not** an identity
credential; optional one-line note. Linear, one lane per asset. No branches, no DAG,
no merge, no delta compression.

**DBV2-R22 — stage A is Datum's own revision lane. DBV2 builds no git at all.**
Owner: *"My desire was to implement a simple system that has some versioning
without requiring git."* The design driver never wanted git present, so git is not a
feature switched off — it is absent. A later privately-held git **export** stays
possible, as consequence 5 of R22.

**DBV2-R12 — pinned is the default.** A design keeps the revision it was built
against until a user or agent explicitly updates it.

**DBV2-R13 — instance deltas survive an update.** On an explicit update, the
design's deltas re-apply to the new revision: refdes and value text position, size,
rotation, visibility, and layer reassignments. **R9 is the mechanism that makes R13
possible** — an override keyed to a stable element id survives automatically.

Two cases handled explicitly rather than silently:
- **the element no longer exists** — the override is **reported** to the user, never
  silently dropped.
- **the geometry changed under the override** — anchoring mode (absolute vs relative
  to a body feature) is **OPEN**, probably per property. §8 H-8.

**Measured retention cost, per kind** (payload bytes per revision):

| kind | revisions | total | avg | min | max |
|---|---:|---:|---:|---:|---:|
| symbol | 17,527 | 86.9 MB | 4,957 B | 1,266 | 48,574 |
| unit | 17,527 | 46.0 MB | 2,622 B | 270 | 43,619 |
| footprint | 3,145 | 28.6 MB | 9,089 B | 1,057 | 47,783 |
| padstack | 56,227 | 20.1 MB | 356 B | 312 | 401 |
| package | 3,144 | 7.3 MB | 2,319 B | 481 | 22,687 |

One extra revision of every installed footprint costs ~28.6 MB of payload; one extra
revision across the pinned target set is **≈95.6 MB per revision generation.** Store
file 1,552.5 MB against 736.1 MB of content blobs = **2.11× overhead ratio**, which
is the measured size of the indexing cost DBV2-R3 is trying to bound.

**Retention MUST be priced per ASSET GROUP, not per footprint file.** A footprint
does not retain alone — it drags its `package` (2,319 B) and its padstacks (356 B
each). Pricing per footprint file makes DBV2-R23's figure **low by a large factor.**
No retention *policy* is yet chosen (§8 H-9).

**Exactly one reader of per-asset revision history exists**, which is what makes
§6.2's obligation tractable. `revision_parents` has three non-test sites:
`library_store/schema.rs:31` (DDL), `library_store/writer/projection.rs:107` (the
only **write**) and `library_store/v2/search.rs:49` (the only **read**).
`library_history` and `library_timeline` are **not** per-asset revision history —
they are the store's undo/redo transaction log (`v2/history.rs`) and were miscounted
as history readers in earlier greps.

### 4.8 Imported-immutable vs authored-mutable — DBV2-R4

Assets derived from an external corpus and assets a person authors are different
kinds of thing and are not stored by one mechanism.

**The requirement stands on lifecycle, not size.** The original size justification
was wrong by a factor of seven — revision history is 60 MB of 1,552 MB, **3.9%**.

**The lifecycle consequence, stated precisely — revision 3 narrows this.**
`migration::begin` (`job.rs:72-81`) refuses any store that is not generation 0 with
zero heads: `if generation != 0 || heads != 0 { … "migration starts only in an empty
private destination" }`. The live store is generation 4 with 97,567 heads, so **bulk
re-migration into it refuses categorically.** Separately, `library_store/backup.rs:12-14`
refuses a cutover onto an existing path, so `migration_finish` can never land on the
live file.

**What that gate does NOT block, and an earlier reading of this specification got
wrong:** `Request::Import` and the `--add-missing-from` path are a **different
action** and are **not** gated by the generation-0 check (§10). So improving the
converter is not absolutely cut off from the installed catalog — assets can be
*added*. What remains impossible is **re-shaping the 3,144 already installed**, since
that needs a re-migration the gate refuses, leaving only a per-asset repair path.

R4 therefore stands on the narrower and still-sufficient ground: **separating
imported-immutable from authored-mutable is what makes a full re-import an ordinary
operation instead of an impossible one** — which is precisely what DBV2 needs, since
the whole catalog will be re-imported into the new shape.

### 4.9 Projections and plasticity — DBV2-R5 / R14

Governed §9.B already states `search_documents` is *"derived, rebuildable and
generation-qualified; never payload authority."* DBV2 extends that to every §4.3 table
and every §4.4 index: **mechanically projected, written only by the engine transaction,
and rebuildable from durable records.**

**Projections have TWO authoritative inputs, not one** (§4.11): the **immutable revision
payload** for every column derived from asset content, and the **revision-specific
`asset_triage` record** for every triage criterion's state and basis. A rebuild joins
both. **A projection rebuilt from the payload alone is incomplete, not merely stale** —
it would reset a reviewed verdict to `pending`, because review changes no payload byte.
§9.3 condition 15 tests exactly that.

**Narrowed against the design record: payloads are NOT disposable and are NOT
files.** Only projections are rebuildable.

**Plasticity (R14):** a new field is a new key, not a migration; **unknown fields are
preserved, not rejected** — an older Datum reading a newer asset must not fail and
must not silently discard what it did not understand; the index is rebuilt, never
migrated.

**Measured conflict this specification must resolve:** `deny_unknown_fields` appears
**17 times** in `crates/engine/src/pool/`, including on Padstack, MountingHole,
FootprintDrawing, FootprintCurve and the process faces. That setting makes a newer
field a hard parse failure in an older reader — the exact opposite of R14. DBV2
relaxes it on payload-carrying types and retains it on wire-protocol types.

### 4.10 Annotation objects and typed layer identity — the complementary half-build

**This is the structural reason the import refactor cannot settle layer and text
work inside the importer, and it is stated by construction rather than by
assertion.**

The library model and the board model are each half-built, **in opposite
directions:**

| | layer identity | annotation objects |
|---|---|---|
| **footprint / library** | **typed, complete** — 10-variant `FootprintDrawingLayer` | **impoverished** — `Primitive::Text`, no dimension |
| **board** | **untyped `LayerId = i32`**, magic numbers | **rich** — `BoardText`, `Dimension`, `Keepout` |

**Evidence, each a type definition at a cited site.**

`crates/engine/src/pool/mod.rs:364` — the footprint text primitive:

```rust
Text { text: String, position: Point, rotation: i32 }
```

`crates/engine/src/board/board_types.rs:139` — the board text object:

```rust
BoardText { text, position, rotation, layer: LayerId, render_intent, family,
            family_source, style, height_nm, stroke_width_nm,
            h_align, v_align, mirrored, ... }
```

**Three fields against thirteen-plus.** The footprint text model has no layer, no
height, no stroke width, no alignment, no mirroring, no render intent and no font
family. **A footprint cannot express silk minimum feature width**, which is exactly
what DBV2-R28's filled-outline silk requirement needs.

`crates/engine/src/ir/geometry.rs:108` — `pub type LayerId = i32;`. Board layer
identity is a **bare integer with no enum**: `default_dimension_layer()` returns `0`
(`board/dimension.rs:3-5`) and an annotation test fixture writes `layer: 41` as a
literal. A survey of `^pub enum .*Layer` across `crates/engine/src/` finds only
`PadLayerConnection`, `StackupLayerType`, `PadstackLayerSpan` and
`FootprintDrawingLayer` — **no board layer enum.**

**The capability the refusal names already exists and the footprint cannot reach
it.** `crates/engine/src/text/semantic.rs:7`:

```rust
pub enum TextRenderIntent { Manufacturing, Annotation, Branding,
                            Documentation, UiPreview }
```

with an outline engine at `crates/engine/src/text/outline.rs` exercising
`Manufacturing` and `Annotation`. **`TextRenderIntent` already encodes the owner's
own distinction** — text plotted to the silk CAM versus text that exists for
reference and is not plotted — and it is precisely the mechanism §3.3's
vendor-branding rule needs. Board text consumes it; footprint text cannot see it.

`board_types.rs:127` gives the dimension object that §3.9 needs:

```rust
Dimension { uuid, from, to, layer: LayerId, text: Option<String> }
```

and `Keepout { uuid, polygon, layers: Vec<LayerId>, kind: String }`. **A footprint
can carry neither.** A search of `crates/engine/src/pool/` for `Dimension` returns
only `PackageBodyDimensions` and `IpcSourceDimensions` — measurements *of* a
package, not drawn dimension annotations. Footprints do carry `pour_keepouts`
(`footprint.rs:80`), so the keepout half exists at footprint level in its
single-kind form and the dimension half does not exist at all.

**DBV2 REQUIREMENT — the two models exchange their built halves:**

1. **The library model gains the board's annotation objects.** Footprint text
   carries layer, render intent, height, stroke width, alignment, mirroring and font
   family — whether by adding a layer field to `Primitive::Text` or by promoting
   footprint text to the `BoardText` model is a schema choice this specification
   leaves to implementation, but **the field set is required, not optional.**
2. **A footprint-level dimension object exists**, structurally equivalent to
   `Dimension { uuid, from, to, layer, text }`.
3. **A footprint-level keepout carries its restriction kind set** (§3.4), not only
   copper-pour.
4. **The board model gains the library model's typed layer identity.** `LayerId`
   stops being a bare `i32` whose values are KiCad's layer numbers (§3.6).

**Keeping a dimensions layer is right in intent, but the layer is not the missing
piece** — `UserDrawings` already exists. The missing piece is the dimension
**object**. A dimension placed on a user layer as text is the KiCad failure mode
repeated inside Datum: a drawn string where a constraint belongs.

**Scope limit, stated because the evidence is type definitions.** Every claim in
this subsection is a type read at a cited site. **No behavioural claim is made**
about what the GUI exposes or whether these objects are reachable through an
ordinary designer workflow, and **the schematic editor was not inspected.**

### 4.11 One per-asset validation and triage record — not three flags

Three requirements independently need per-asset triage state, and specifying it once
is both correct and less work than three flags:

| requirement | the per-asset state it needs |
|---|---|
| **DBV2-R25** | origin criterion — pass / fail per asset, with its basis |
| **DBV2-R1** (reframed) | obsolescence filter — survives rework or does not |
| **DBV2-R30** | legacy-process flag — adhesive: examined, modernized or removed |

**DBV2 specifies one mechanism: a per-asset validation and triage record carrying a
SET of named criteria, each with a state and a reason.** Not a column per question.

```
asset_triage(asset_uuid, revision_digest, criterion, state, basis, recorded_at)
  PRIMARY KEY (asset_uuid, revision_digest, criterion)
  criterion : TEXT   -- 'origin', 'obsolescence', 'legacy_process', ...
  state     : TEXT CHECK in ('pass','fail','pending','not_applicable')
  basis     : TEXT   -- why; never empty when state is pass or fail
```

`footprint_meta.origin_status` / `origin_basis` in §4.3 are the **projection** of the
`origin` criterion for query, under §4.9's rule — the record above is the authority.

#### TWO authoritative inputs, named — this resolves a conflict with §4.9

§4.9 says every metadata projection is *"mechanically projected from the source revision
payload."* §4.11 makes `asset_triage` authoritative for the origin verdict. **Those two
statements conflict, and grading exposes it:** reviewing an unchanged revision from
`pending` to `pass` changes no payload byte, so a rebuild sourced only from the payload
would reset the verdict to `pending` and **silently discard the review.**

**DBV2 therefore declares two authoritative inputs for the projection, explicitly:**

| projected column group | authoritative input |
|---|---|
| every §4.3 column derived from asset content — names, dimensions, counts, flags, hashes | the **immutable revision payload** (§4.9) |
| `origin_status`, `origin_basis`, and every other triage criterion's state and basis | the **`asset_triage` record**, keyed `(asset_uuid, revision_digest, criterion)` |

A rebuild joins both. **A projection rebuilt from the payload alone is incomplete, not
merely stale**, and §9.3 condition 15 tests exactly that. This is not an exception to
§4.9's "projections are rebuildable" rule — both inputs are durable records, and the
projection remains fully derivable from them. What is excluded is the idea that the
payload is the *only* input.

**Why the verdict cannot live in the payload.** An origin verdict is a statement *about*
a revision made *after* it was sealed. Writing it into the payload would change the
content hash, which would make the reviewed revision a different revision from the one
that was reviewed — and §6.2 keys refusal suppression on exactly those digests.

**The constraint this must satisfy:** it must not become a third empty column beside
`standards_basis` and `style_profile_assertions`, both **measured empty across all
97,567 assets.** A criterion whose `state` is `pass` or `fail` with an empty `basis`
is a schema violation, not a sparse row.

**Why this is a requirement and not a convenience:** §3.5's measurement shows 26 of
82 adhesive files use the layer for something that is not adhesive, so a naive remap
*"would hand the fab 26 files' worth of decorative rings as glue-dispense
instructions."* The chosen disposition — carry the function and treat the 26 as a
rework defect under DBV2-R25's origin criterion — **only works if there is a place
to record the per-asset verdict.** This is that place.

#### Refusal granularity — a primitive is dropped, only an asset is refused

**DBV2 RULE:** a degenerate or uncertifiable **primitive** is dropped with a recorded
per-asset finding in `asset_triage`. **Only an unrepresentable ASSET is refused.**

Measured cost of not having this rule: **96 zero-length `fp_line` nodes across 51
files** and **3 degenerate arcs** (three collinear or coincident anchors) currently
cost **52 whole assets.** The refusals are *correct about the geometry* — an arc
through three collinear points does not exist, and a zero-length stroke is an
authoring accident — and *wrong about the unit of refusal.*

**These 52 are NOT an additional unlock — they are already inside family #8's 154**
(`ArithmeticRange` 102 + `InvalidPolygon` 50 + `InvalidArc` 2), which is already inside
the 1,292 subtotal. **Counting them again as "52 free" double-counts them**, and an
earlier revision of this specification did exactly that. What this rule changes is
**how** those assets are recovered — by policy rather than by curve engineering — and
**what the ceiling means**, not the headline total.

At asset-level refusal granularity the arithmetic ceiling is 15,416 − 52 =
**15,364 (99.66%)**; at primitive granularity it returns to the printed-cause maximum
of 15,412, with the four unprinted causes **unexamined rather than proven
unreachable**. The rule costs one sentence here and no engineering.

**It also covers source features Datum does not model — but a net tie is NOT one of
them.** Measured: **39** corpus files declare `net_tie_pad_groups` (25 of which refuse
on that cause today) and **12** declare `group`.

**The finding is the fallback for features with no native representation, never for
data this specification requires.** §9.4 condition 28 governs net ties and its
definition is used throughout this document: **capture requires the typed pad group**,
and an `unsupported_source_feature` finding **alone fails capture**. A net tie is a
real component that deliberately shorts its declared pads, and that declaration is
exactly the data that makes it correct — so it is carried, not annotated.

Features with genuinely no native representation — **group-bearing assets, whose
population is 44 and not the census's 12 first refusals (condition 27D)** — import with a
recorded `unsupported_source_feature` finding naming the feature. That is **level (a)
capture only** under condition 28's vocabulary, and the loss is then visible and
re-importable instead of silent.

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

## 5. Measured basis for the shape

### 5.1 The measured problem

Read-only, `library.sqlite`, generation 4, `PRAGMA query_only`.

| | |
|---|---:|
| file | 1.552 GB |
| asset records | 97,567 |
| footprints installed | 3,144 of 15,416 source (20.4%) |
| **actual asset data** | **189 MB — 12%** |
| search / lookup projection | 446 MB — 29% |
| retained KiCad source (15,416 s-expression payloads) | 153,331,112 B = **146.2 MiB = 153.3 MB** |
| fingerprint / manifest records | 31 MB |
| duplicate symbol wrapper records | 145 MB |
| migration scaffolding | 109 MB |
| revision history (the journal) | 60 MB — 3.9% |
| bookkeeping per record | ~6.9 kB |
| padstack assets / padstack revisions | **56,225 / 56,227**, holding 20.1 MB |
| distinct padstacks ignoring IDs | 771 — sharing **candidates**, not confirmed |
| records edited since import | **3** |
| distinct property keys across 576,473 rows | 13, none parametric |

**88% of the file is **overhead**, which is not the same as garbage** — a distinction
the design record had to make twice. **The reclaimable share is UNKNOWN.** 446 MB of
the overhead is a *functional* search index that DBV2 must **replace at some cost**
(DBV2-R5/R6), not delete, so **no net saving can be stated until a replacement index
is sized.** The journal is not the cause — at 3.9% it is nearly free. The projection
is.

**And the asset data itself is correctly sized.** A real 2-pad footprint record is
**2.6 kB, 47% of which is drawing geometry.** DBV2-R3 is not a fight against asset
payloads; it is a fight against the 1.363 GB around them.

**Unit convention, because two figures in the design record read as a conflict and
are not one:** retained source is **153,331,112 bytes**, which is 146.2 MiB and
153.3 MB. The "146 MB" and "153 MB" figures are the same measurement in different
units. Likewise **56,225 padstack assets carry 56,227 padstack revisions** — two
different counts of two different things, not a discrepancy. This specification
states bytes where the unit could be ambiguous.

### 5.2 Query cost — decomposed

**Revision 0 attributed a 228× improvement to the table split and stated the
prototype stores were gone. Both claims were wrong.** The stores are on disk at
`/tmp/claude-1000/-home-bfadmin-Documents-datum-eda/e0ca6b77-81fd-4a80-a900-43de4855dc6c/scratchpad/v2_dedup.sqlite`
and `…/v2_split.sqlite`, dated 2026-11-22. Re-measured 2026-11-25 on read-only
copies, 13,658 footprints, query `mounting='smd' AND pad_count=2`, 1,099 rows, 20
warm iterations, median reported:

| configuration | median | query plan |
|---|---:|---|
| one table, geometry blob present, single-column index | **96.53 ms** | `SEARCH fp USING INDEX fp_mount (mounting=?)` |
| one table, geometry blob present, **composite** index | **0.437 ms** | `SEARCH fp USING COVERING INDEX m_mount2` |
| split metadata table, composite index | **0.455 ms** | `SEARCH fp_meta USING COVERING INDEX m_mount` |

**The 228× is the composite covering index, not the table split.** Row one
reproduces design record §3I's 95.59 ms and row three reproduces its 0.42 ms, but row two — the
same single table with the blob still in it — is as fast as the split. A covering
index never reads table pages, so the blob in the row is never touched. design record §3I's causal
story (*"a geometry blob in the same row drags geometry pages through memory on
every metadata scan"*) does not hold for that measurement.

**What the split is actually worth,** same stores, same method:

| query | one table | split | ratio |
|---|---:|---:|---:|
| covering filter | 0.437 ms | 0.455 ms | **1.0× — none** |
| non-covering filter (must fetch the row) | 18.09 ms | 1.08 ms | **16.7×** |
| full metadata enumerate | 16.07 ms | 13.78 ms | **1.17×** |

**DBV2-R15 therefore stands at 16.7×, confined to queries that fetch rows rather
than being answered from a covering index.** The bounded 1.17× on a full scan is
explained by large blobs living on overflow pages, which SQLite does not read for
columns a query does not select.

**Two consequences for this specification:** index shape is part of the schema
(§4.4), and DBV2-R15 is **narrowed, not withdrawn**.

**ONE disposition for R15, stated here and nowhere else — §7.1 defers to this
paragraph.** The metadata/geometry split is **ADOPTED**, on the measured 16.7× for
row-fetching queries, and it is **not** adopted on the 228×, which was the index.
Its qualification is part of the requirement: the benefit applies to queries that
**fetch rows**, is ~1.17× on a full metadata scan, and is **nil** for a query a
covering index can answer. A workload served entirely by covering indexes gains
nothing from the split and still pays its join.

**Evidence status, per clause:** the 16.7× / 1.17× / 1.0× figures are **measured**
(Python harness, prototype stores, warm, §11); the adoption is a **spec-author
decision** on that measurement; DBV2-R15's original 228× justification is
**withdrawn** (§12.1).

**v1 comparators, 3,144 footprints, key-value `properties` path:** smd + 2 pads
70.50 ms; 3-field filter 80.86 ms; full enumerate 139.01 ms. These are a 4.3×
**smaller** corpus than the prototype figures, so the two sets are not equal-size
comparisons. Where the design record states ratios it states them **per query, with
both corpus sizes named** — 168×, 65× and 12× for the three rows that have a
comparator at all — and the earlier blended *"50× to 170×"* was withdrawn because
four of its seven rows had no v1 comparator. This specification treats even the
per-query ratios as **unequal-corpus comparisons**, not speedups, and §9.3 condition
8 measures the real figures on the candidate at one scale.

**ALL figures in this subsection are a PYTHON harness against SQLite. The Rust-path
cost is UNMEASURED and no bound is claimed in either direction.** The engine adds
layers, typed deserialization and possibly IPC that the harness never exercised.
Both *"these carry to Rust unchanged"* and *"Rust will beat it, so this is a
pessimistic bound"* were struck as inference during the design work, and this
specification does not restate either.

**One further figure that must not be read as a sharing rate:** the `v2_dedup`
prototype holds 327,508 `fp_pad` rows against 3,665 stored `pad` rows. That is the
**prototype's stored count after byte-level dedup of the serialised padstack**, not a
production sharing rate. Production sharing stays contingent on geometry, process
fields and reference behaviour agreeing — the same contingent status as §5.3's 771
candidates.

### 5.3 Size — each reduction with its measured basis

DBV2-R3 is "the smallest stored footprint that preserves full fidelity." Each item
is a measured quantity, not a target. **No aggregate size target is stated** (PM051).

- **Padstack dedup** — 56,225 rows, **771 distinct ignoring IDs**. Specified as
  identity-preserving reuse of one padstack revision across footprints per governed
  §9.C C6. The 20.1 MB they hold is small; the larger figure is `owned_features` /
  `owned_feature_identity` at 138 MB including indexes. **Expected saving is not
  stated** — a reduction carries a measured figure or none.
- **Duplicate symbol wrappers — 145 MB.** 17,527 symbols and 17,527 units, 1:1. A
  unit with exactly one symbol stores one record, not two, under governed §9.C C8
  (Unit owns pin identity, Symbol owns graphics). **OPEN**, §8 H-2.
- **Migration scaffolding — 109 MB.** `migration_payloads` 35 MB,
  `migration_inventory` 22 MB, `migration_members` 11 MB, `migration_edges` 6 MB and
  siblings. Staging state for a completed migration; **droppable after cutover**,
  retaining only the provenance §6 requires.
- **Retained KiCad source — 146 MB.** Retained through development, dropped at ship
  (§6).
- **Compression is per-asset-kind optional, never global.** Measured counter-cost:
  decompression sits on the single-asset open path, the path a human notices most
  (0.091 ms measured with decompression). DBV2-R2 takes precedence over R3.

**Prototype file sizes, for the record and against misreading:** `v2_dedup.sqlite`
104,235,008 B; `v2_split.sqlite` 80,252,928 B. **97.68% of that 23,982,080 B
difference is objects the split store simply does not have** — `fp_pad` 14,213,120,
its `fpp` index 8,212,480, `pad` 860,160 and `pad_shape` 139,264 = 23,425,024 B. The
split prototype omits the padstack and footprint-to-pad link tables entirely, so it
establishes **nothing** about how much space an equivalent library would save.

---

## 6. Retention and provenance across shipment

### 6.1 Retention — three lanes, all decided

| what | policy | source |
|---|---|---|
| KiCad source artifacts | retained through development, **dropped before ship** | owner 2026-11-22; DBV2-R25 |
| Datum's own intermediate rework copies | **retained** | owner 2026-11-24 |
| import tooling | not shipped | owner 2026-11-22 |

**A consequence of lane (c) that governs this whole document: a permanent artifact
cannot cite a transient one as its route.** The import tooling is scheduled for
deletion, so any clause in this specification whose meaning depends on that tooling's
CLI verbs, call paths, configuration files or field values **stops being evaluable the
moment the lane is executed.** That is a durability defect, not merely a misplaced
detail, and it is why §10's publication bullet was compressed to the facts that survive
the tooling's removal (§12.16) and why §9.1 condition 2's bar is stated so it can be
evaluated from the store alone. **An acceptance bar that cannot be evaluated once the
tooling is gone is not a bar on the database.**

Owner, 2026-11-22: *"why is the kicad anything being stored? once the database is
created we have no need for the tooling use to import the data or the source
artifacts."* And on ship: *"before it goes live all kicad work will be gone."* The
source is a **build-time input**, not stored data.

**DBV2-R24 — Datum ships this library**, and no asset reaches a user in its imported
form. Owner's controlling sequence: *"importation of the assets and recodeing to the
database is just the begnining not the end."* Import, then rework, then ship.

**DBV2-R25 — origin status is a per-asset pass/fail criterion** with a recorded
basis, graded by the rework campaign. It is `origin_status` + `origin_basis` in
§4.3, typed, not free text, and it must not become a third empty column beside
`standards_basis` and `style_profile_assertions` (both measured empty across all
97,567 assets).

The predicate is mechanically checkable **while source is retained**: every migrated
revision's provenance carries `sources[].retained_blob` and the raw bytes are in
`content` (measured: 15,416 s-expression payloads, 146 MB). The check asks *"does any
inherited expression survive?"* — no coordinate, curve or arc parameter inherited
from source; courtyard, silk and mask derived by Datum's rules; text placement from
Datum's layout rules; naming by Datum's convention; symbols drawn to the ratified
style profile. **Strictly-parametric footprints pass by construction** — nothing was
inherited, because the land pattern is computed from a package code and a published
dimensional standard.

**Measured size of that lever, and it is smaller than the roadmap assumed.** Of
15,416 footprint names, **3,492 (22.65%)** match a strict parametric family where a
published package code plus size, pitch and pin count determines the land pattern;
**11,924 (77.35%)** do not.

| family | count |
|---|---:|
| pin header / socket array (`PinHeader_NxM`, `PinSocket_NxM`) | 2,070 |
| QFN / DFN / SON / LGA | 525 |
| SOIC / SOP / SSOP / TSSOP / MSOP | 267 |
| DIP / SDIP / PDIP | 183 |
| BGA / CSP | 115 |
| chip 2-terminal metric (`R_0402_1005Metric` form) | 102 |
| screw terminal array | 91 |
| QFP | 83 |
| SOT | 56 |

The unmatched remainder is dominated by vendor-specific geometry no package code
determines: Connector_Molex 812, Inductor_SMD 668, Connector_JST 558,
Capacitor_THT 384, Connector_FFC-FPC 372.

Three consequences for this specification:
- **The generate-rather-than-store lever is capped at roughly one fifth of the
  corpus.** Real, but not the dominant term in DBV2 sizing, and DBV2-R1 must not be
  set on an assumption that most of the corpus is generatable.
- **The largest generatable block is connectors-on-a-grid (2,070), not IC packages
  (1,229 across all six IC families).** A generator built IC-first would address the
  smaller half — the opposite of the intuition the roadmap has carried.
- 102 chip 2-terminal metric entries is small for the most mechanically regular
  family in electronics, which suggests the passive libraries are already
  near-minimal and the bulk is genuinely irregular.

**The predicate above is a STEWARD PROPOSAL, not an owner-ratified bar** (§8 H-10).
The owner ratified that origin status *is* a per-asset pass/fail criterion; he did
not ratify *"no inherited coordinate from `retained_blob`"* as the test. Freezing an
acceptance bar graded by the process that executes it is exactly what CLAUDE.md
forbids, so this predicate needs ratification before the rework campaign grades a
single asset against it.

### 6.2 The shipped inventory must carry superseded source keys

The picker suppresses a stale refusal after a repair by walking active revision
history keyed on **source locator and source-file fingerprint**
(`library_store/v2/search.rs:49`, the single reader of per-record revision history).
The §4.7 revision record lists the **native content hash**, which identifies
different bytes.

**Removing the source payload at ship therefore breaks refusal suppression unless
DBV2 carries a durable superseded-source key.** DBV2 specifies that the development
inventory and the shipped inventory are declared **separately**, and that the shipped
inventory retains, per asset, the superseded source keys needed to answer *"which
source keys have been superseded"* without a `revision_parents` parent walk.

---

## 7. Stage three — storage mechanisms: retain, change, replace

**This stage is not complete and this specification does not pretend it is.** §7.1
records what is assessed. §7.2 records what is not. A structure absent from both
lists has not been considered, and **silence here is not retention** — that was
revision 0's error (§12.3).

### 7.1 Assessed, with a verdict and its ground

| mechanism | verdict | ground |
|---|---|---|
| key-value `properties` for queryable fields | **REPLACE** with §4.3 typed tables | 576,473 rows, 13 keys, N self-joins for N fields; measured 70.50 ms |
| key-value `properties` for parametric values | **RETAIN** in the interim | §4.5 — no parametric population exists to lay out |
| `search_documents` | **RETAIN**, already governed as rebuildable | §9.B states it; §4.9 extends the rule |
| single-table metadata + geometry | **CHANGE** to split — disposition owned by §5.2, qualified to row-fetching queries; not re-decided here | §5.2 |
| single-column indexes on filter fields | **REPLACE** with composite covering | §5.2, this is where the 228× actually was |
| `migration_*` staging relations | **DROP** after cutover | §5.3, 109 MB of completed-migration state |
| retained source blobs in `content` | **DROP** at ship, retain in development | §6.1 |
| `deny_unknown_fields` on payload types | **CHANGE** — relax on payloads, retain on wire types | §4.9, 17 measured occurrences conflict with R14 |
| `migration::begin` generation-0 precondition | **CHANGE** | §4.8 — it is what makes re-import impossible |

### 7.2 NOT yet assessed — carried forward as stage-three work

The following governed §9.B relations are **not** assessed by this document. Revision
0 listed them as "UNCHANGED", which asserted a verdict this specification had not
earned:

`store_metadata`, `content`, `records`, `assets`, `revisions`, `revision_parents`,
`dependencies`, `collection_members`, `workspace_heads`, `library_transactions`,
`local_ids`, `resolved_snapshots`, `adoption_receipts`.

Each needs the same treatment as a §7.1 row: a verdict with a ground. Until then
they continue to govern under `SHARED_LIBRARY_ASSET_SPEC.md` §9.B **by default, not
by decision.** Two carry a known question already: `content` as the single blob home
interacts with §5.3's compression decision, and `collection_members` /
`dependencies` are part of the 446 MB projection measured in §5.1.

---

## 8. Open holes — named, with deciders

> **H-1…H-19 are IDENTIFIERS, not a count of open decisions. Read the status on each
> row.** The identifiers are **retained permanently for traceability** — a closed or
> withdrawn hole keeps its number so that citations to it elsewhere stay resolvable — so
> **the highest identifier is not the number of unresolved questions.** Statuses in use:
>
> | status | meaning | examples |
> |---|---|---|
> | **open** | an unresolved question with a named decider | H-6, H-10, H-19 |
> | **narrowed** | the question survives in a smaller form; the discarded part is recorded | **H-14** (reserved to card edges and cut-outs; the general capability withdrawn), H-17 |
> | **closed** | answered, or the question was malformed and is withdrawn | **H-7** (closed 2026-11-25, the question was malformed) |
> | **resolved as a question** | not a specification decision at all, replaced by an obligation recorded in place | **H-18** (now a qualification obligation) |
>
> **Why new identifiers appeared during a correction pass:** each was **concealed by a
> defect** until the defect was fixed. Condition 9 asserting *"full corpus scale"* on an
> empty-store list hid both the fixture question (H-18) and the unasked revision-selection
> question (H-19) — **you cannot close a contradiction without naming what it was
> concealing.** *That explains the additions; it is not a claim about what any particular
> movement in the count would mean.*

None blocks the rest of this document. Each names who decides and what would settle
it.

- **H-1 — parametric physical layout.** Per-category tables, one sparse table, or
  typed key-value restricted to numerics. **Cannot be settled by measurement:** 13
  property keys, three shapes, zero rows carrying a unit. Decide on migration and
  integrity grounds, or leave deferred per §4.5. *Decider: owner or standing PM.*
  > **Rule 8 cannot be satisfied here.** No second professional implementation is
  > available to this project to check a parametric-storage shape against, and the corpus
  > supplies no parametric data at all. **Status is "cannot be checked from here," not
  > "unchecked."**
- **H-2 — symbol/unit wrapper collapse.** Whether a unit with exactly one symbol
  stores one record or two, under governed §9.C C8. Worth 145 MB measured.
  *Decider: spec author, needs review.*
- **H-3 — internal layer-function vocabulary, NARROWED.** The blocker design record §3R recorded
  (*"a remap cannot be specified against an unacquired target"*) is **closed**: the
  Gerber X2 `.FileFunction` enumeration is acquired and recorded, six of ten
  `FootprintDrawingLayer` variants resolve against it, and §3.6 fixes the per-layer
  survival decision for all ten. **What remains open is narrow:** whether Datum's
  internal identity adopts the Gerber X2 function names directly or IPC-2581
  `LayerFunction`. IPC-2581 and ODB++ are still unexamined and IPC revision currency
  is an existing PM029 acquisition item. This blocks no schema work in §3.6.
  *Decider: owner (new mechanism), under PM029.*
- **H-4 — symbol style profile.** `style_profile_assertions` is empty on all 17,527
  symbols and nothing consumes it. IEEE-315, IEC 60617, JIS C 0617, or per-asset
  with a named default. The only standard "locked" in the repo is a self-citing IEC
  60617 lock the owner never ratified. **This does not block the schema** — the
  column exists either way. It blocks the **rework** specification, because an
  unratified default would be written into every symbol the campaign touches.
  *Decider: owner.*
  > **Rule 8 cannot be satisfied here.** Settling a symbol style standard needs a second
  > professional implementation and a standards text, neither held. The corpus exhibits
  > KiCad's choice and that is not evidence. **Cannot be checked from here.**
- **H-5 — R20 / R21 over absent substrate, NARROWED 2026-11-25 and it is narrower than
  stated twice before.** What is measured empty is **MPN and manufacturer**:
  `manufacturer` carries one distinct value across 17,527 installed symbols and that value
  is empty; in source, 1 MPN and 4 Manufacturer values are non-empty of 22,583; AASc-009
  is satisfied vacuously at 0 of 576,473 rows.

  **But "absent purchasing substrate" was too broad.** Measured over the same 22,583
  source symbols, **separating PRESENCE from CONTENT** because a present field is not a
  populated one:

  | source property | present | **non-empty** |
  |---|---:|---:|
  | `Datasheet` | 22,583 — 100% | **21,817 — 96.6%** |
  | `Description` | 22,583 — 100% | **22,251 — 98.5%** |
  | `ki_keywords` | 22,218 — 98.4% | 22,218 — 98.4% |
  | `ki_fp_filters` | 21,444 — 95.0% | 21,444 — 95.0% |
  | `Footprint` (the symbol→footprint binding) | 22,583 — 100% | **17,877 — 79.2%** |

  All of them are **already carried into the store today** as `LibrarySymbolField`
  entries (§3.9). R17/R18 describe `datasheet` as a Part field with no source; **there is
  a source at 96.6% non-empty coverage, in the store now.** So R20/R21's deferral rests on
  **MPN and manufacturer specifically** — 1 and 4 non-empty of 22,583 — while the
  datasheet substrate is present rather than missing.

  **The figure that matters is the non-empty one**, because the requirement needs content
  and not a key: 766 symbols carry an empty `Datasheet`, and **4,706 carry an empty
  `Footprint`**, which is the more direct symbol→footprint binding and the weakest of the
  five. *Decider: owner, on a narrower question than previously put.*
- **H-6 — DBV2-R2's two numbers and R6's budget.** The human latency ceiling, the AI
  throughput floor, and the per-asset index budget. **Not owner-derived** — owner,
  2026-11-23: *"these are not owner derrived values."* Authority is the DERIVATION,
  per PM051. Measured anchors available: 4.6 kB per asset in v1; 1.2 kB per object
  in Horizon's derived index. *Decider: derivation under PM051.*
- **H-7 — CLOSED 2026-11-25, and the question was malformed.** It asked for a
  "sufficient" final library size. The owner's recorded decision is **maximal capture
  followed by curation**: capture as much as the corpus allows, and let the **shipped**
  count emerge from rework. So there is no single number to decide — there is a
  **capture bar** (§9.1 condition 2: ≥15,001 distinct native identities, with capture,
  picker visibility and engineering support reported separately) and a **shipped set**
  that is an output of the rework campaign, not an input to this specification. R1 is
  graded on capture; curation answers the rest.
- **H-19 — how DBV2 uses or replaces `workspace_heads`. CORRECTED 2026-11-26: the
  selector EXISTS, and revision 39 was wrong to say otherwise.** Verified in all three
  places: governed `SHARED_LIBRARY_ASSET_SPEC.md` §9.B defines **`workspace_heads`** as
  *"workspace/branch identity + asset UUID; exact selected revision; generation guard"*;
  **§7.2 of this document lists it as continuing to govern under the governed spec pending
  assessment**; and the live Rust schema declares it —
  `CREATE TABLE workspace_heads(asset_uuid TEXT PRIMARY KEY, revision_digest TEXT NOT NULL, FOREIGN KEY(asset_uuid, revision_digest) REFERENCES revisions(...))`
  (`library_store/schema.rs:34`).

  **So the open question is a REDESIGN question, not a missing mechanism: how DBV2 uses or
  replaces this relation — and it must be assessed before any new selector is proposed.**
  A second selector introduced alongside it would be a redundant tool, which the Lean rule
  makes a defect.

  **The covering-index concern revision 39 raised is answered as to FEASIBILITY, and the
  evidence is the independent review's, not this document's.** In **the independent review's
  SQLite fixture**, joining on `asset_uuid` and `revision_digest` **preserved the
  covering-index lookup on `footprint_meta`** and added a **separate lookup on
  `workspace_heads`.** So 9N's plan assertion is **satisfiable as written and §4.4 does not
  need to change for it.**

  > **That is a query plan, and a query plan establishes FEASIBILITY — not performance.**
  > **Rust-path cost remains UNMEASURED**, which is exactly the debt §5.2 records and
  > condition 9N exists to discharge. *A plan showing a covering lookup does not tell you
  > what the lookup costs through the Rust path, and treating it as if it did would be the
  > presence-versus-content confusion §11 names.*

  **Three things the assessment must still resolve. The first two were conflated in
  revisions 39–40 and are separate questions with different answers:**
  1. **Workspace/branch identity is genuinely ABSENT.** `asset_uuid` is the sole primary
     key (`schema.rs:34`), so there is **no explicit workspace or branch key** and the
     table holds **one head per asset — a single workspace.** Whether DBV2 needs the branch
     dimension is an open question for this assessment, and **9N is measurable either way.**
  2. **Generation tracking is PRESENT, and revision 40 was wrong to say the table declares
     "neither".** Version-2 installation adds the column —
     `ALTER TABLE workspace_heads ADD COLUMN generation INTEGER NOT NULL DEFAULT 0`,
     backfilled from `store_metadata` (`schema_v2.rs:161-162`) — and the write transaction
     implements guard semantics: it **rejects a stale expected store generation**
     (`v2/write.rs:64`) and **records the new generation on each changed head**
     (`v2/write.rs:549`, inserting `next` with the asset and revision). **`workspace_transactions`**
     carries `expected_generation` and `new_generation` (`schema_v2.rs:168`) — the V2
     relation, declared there and written by the V2 writer; `library_transactions` is its
     V1 predecessor.
     **The open question is narrower than "is there a guard": whether THESE semantics
     satisfy the governed requirement** — a store-wide generation compared on entry and
     stamped per changed head, versus whatever the governed row's *"generation guard"*
     intends. That is an assessment, not a gap.
  3. **`resolved_snapshots` is also in §7.2's unassessed list** and the governed spec gives
     it *"digest PK; format/resolver version; closure digest; exact content refs"* — so it
     may already be the *already-resolved projection* 9N's timing clause contemplates. **The
     assessment says whether it is**, rather than 9N presuming one exists or does not.

  *Decider: this specification, as the §7.2 assessment both relations already owe — not an
  owner decision, not a derivation, and NOT a new mechanism. A numbered decision is needed
  only if the assessment concludes the governed relation must be replaced.*
- **H-18 — RESOLVED AS A QUESTION 2026-11-26. It was never an open decision; it is a
  qualification obligation.** Revisions 36–41 carried it as an owner scoping question —
  *"is the population harness DBV2 implementation work or a separate unit"* — which treated
  a routine implementation-planning matter as a gate on the specification. **It is not a
  hole.** The obligation, which replaces it:

  > **9N must be demonstrated through the IMPLEMENTED NATIVE RUST PATH** as a **realistic,
  > repeatable performance test of the native DBV2 library**, using a reconstructible
  > fixture of **exactly 13,658 selected footprint identities**, **exactly 1,099 anchor
  > matches** (8.0% selectivity), and the **retained older-revision control** (§9.3
  > condition 9N). **Existing footprint data is REUSED in preference to synthesis**, which
  > is what makes the test realistic rather than merely large. **Fixture construction and
  > work packaging belong to the implementation team** — not specification decisions, and
  > needing no owner disposition.

  **And 9N is not the population proof.** The **net +10,001 picker-visible gain is
  demonstrated by the actual import-and-reopen run under CONDITION 1 — 13,145 distinct
  footprints visible in the ordinary picker after import and reopen** — never by 9N's
  fixture. **Condition 2 is a separate requirement with a different count and a different
  state: 15,001 active CAPTURED footprint identities in the store**, which is not a
  visibility claim. *Three counts of comparable magnitude for three unrelated purposes is a
  standing confusion risk, so each is attributed to its own condition wherever it appears.*

  **9N's status: UNMEASURED.** It remains an outstanding test, not a satisfied one, and
  nothing in this resolution measures anything. *What changed is that the measurement is
  now owed by qualification rather than blocked by an undecided question.*

  **Still open and unaffected:** **H-6** holds R2's latency ceiling, throughput floor and
  R6's index budget as a **PM051 threshold derivation**, so conditions 8 and 10 still
  cannot return a verdict; and **9D** remains downstream for the converted-catalog
  comparison. *9N produces numbers; H-6 is what they are compared against.*
- **H-17 — NARROWED 2026-11-25: the tier assignment, not the basis.** Two of the three
  original complaints are now **settled rather than open.** *Derived from the wrong
  question* — **confirmed, and it is recorded as fact** (§4.3): the original §3B
  derivation read the corpus and asked which fields it contained. *No cited basis* —
  **closed**: every column now carries W, S or E, C is explicitly forbidden, and the audit
  found **zero** columns whose only defensible basis is the corpus.

  **What remains open is the tier.** Which columns belong in **F**, **S**, **T** or in
  structured payload is a question about *what a designer actually does*, and the basis
  audit answered *why a column exists* instead. **This is still the gate on DBV2-R2**, so
  H-17 and H-6 remain the same defect from two ends — R2 has no number, and the tiering
  that would make a number meaningful is unreviewed. **~31 columns need a workflow
  review**. **And the "none needs re-derivation" conclusion is LIMITED to what that audit
  established:** it tested each column against **W / S / E / C** and found no column whose
  only defensible basis is the corpus. **It did not test for benchmark-only rationales** —
  forbidden code **B** post-dates it (§4.3, revision 42), and a benchmark basis would most
  plausibly have been recorded as **E** or left uncited. *So the finding is "no column is
  corpus-only", not "no column needs re-derivation"; whether any column rests on B is
  unexamined.* *Decider: owner for the workflow question; spec author for the resulting
  tier, with review.*
- **H-16 — does the load-time artwork warning reach a designer surface?**
  `gerber/artwork.rs:116-118` prints every `ArtworkRangeFinding` to **stderr** at load,
  unconditionally, from all 31 CLI load sites. **stderr is not a designer surface.**
  Whether that line reaches anything a designer reads — a result view, a notice, a log
  pane — or is swallowed at the process boundary is unmeasured, and CLAUDE.md's usability
  doctrine makes reachability the thing that decides whether this is *reported* in
  product terms rather than merely *emitted*. The GUI has its own ungated notice for
  `unassigned_mechanical` (`native_board_graphics.rs:111`) and **no equivalent is known
  for range findings.** Condition 33 deliberately does not grade this; it grades
  escalation. *Decider: spec author after measurement; needs a GUI-surface check in an
  isolated compositor envelope.*
- **H-15 — first-write validation for an authored Part.** Whether R21's checks
  **block** the write or **record a finding** on it. The imported corpus cannot answer
  this (its purchasing substrate is empty, H-5), so it is a product decision about
  authoring behavior. An earlier revision marked this both "deferred" and "open," which
  is a contradiction; it is **OPEN**. *Decider: owner.*
- **H-8 — instance-delta anchoring mode.** Text overrides anchored absolutely, or
  relative to a body feature so they track the asset's evolution. Relative delivers
  the owner's intent in the common case; absolute is what a user expects when they
  deliberately placed something. Probably per property. *Decider: owner.*
- **H-9 — the retention POLICY, priced per asset group.** The three retention
  *lanes* are decided (§6.1); what is not decided is **how many generations are
  kept**. The pricing rule is settled — per asset group, since a footprint drags its
  package and padstacks (§4.7) — and the per-kind figures are measured. The policy
  number is not. *Decider: owner or standing PM, on the §4.7 figures.*
- **H-10 — ratification of DBV2-R25's predicate.** Origin status being a per-asset
  pass/fail criterion is owner-ratified; the mechanical test *"no inherited
  coordinate survives from `retained_blob`"* is a steward proposal. An acceptance bar
  must be fixed outside the work it grades, so this needs ratification **before** the
  rework campaign grades any asset. *Decider: owner.*
- **H-12 — the body-dimension derivation for imported assets.** §3.4 requires it and
  does not choose the input: `F.Fab` outline, the courtyard contour inverted by its
  implied density class, or the package code where §6.1's parametric families supply
  one — and a precedence order among them. **This is the highest-leverage single
  decision in the import question:** if it lands, 154 courtyard refusals vanish with
  guard deletions and no new geometry type; if it does not, an arc-capable boundary
  type is required for the retained contour. *Decider: owner or standing PM; a
  product decision, not a converter decision.*
  > **Rule 8 cannot be satisfied here.** The candidate inputs are all shapes the corpus
  > exhibits or fails to exhibit, and no second implementation is available to check a
  > derivation order against. **Cannot be checked from here** — this one is the owner's
  > domain experience or nothing.
- **H-13 — slot storage form.** `PadstackBore::Slot` stored as **(axes, angle)** or as
  an **end-to-end centreline** (§4.12b). The existing parity constraint at
  `slots.rs:18` exists only because of the axes form. *Decider: spec author, needs
  review.*
- **H-14 — NARROWED to card edges and cut-outs; the general capability is withdrawn.**
  DBV2-R33 removed panelization, which carried most of the justification; castellation
  moved to `Padstack`; `Milling` is withdrawn as a process label with no derivation
  (§4.13). **What remains is two cohorts and neither is resolved here:** card edge (92
  files, 1,155 nodes, 74% of corpus `Edge.Cuts` geometry, 72 carrying a chamfer spec as
  free text) which the owner has **explicitly reserved for a separate conversation**, and
  roughly 100 cut-out assets (288 nodes) which are undecided. **Do not resolve this hole
  before that conversation.** The owner's framing points away from footprint-contributed
  geometry and toward DRC: an edge violation is a warning a designer may knowingly
  accept, which is a rules-domain mechanism, not a library one. *Decider: owner.*
  **Contrast, stated so the gate is not over-applied:** DBV2-R31 and R32 (adhesive as
  a typed process feature) are **NOT** new mechanisms and need **no** numbered
  decision — `Footprint` already carries four typed process features and
  `ProcessOpening` is nearly the same shape (§3.5). Gating a settled owner directive
  behind a decision it does not need would park it for nothing. H-14 applies to §4.13
  alone.
- **H-11 — destination split for the 181 dimensioned annotation nodes.** §3.9
  establishes that the destinations are typed fields — dimension object, keepout with
  restriction kind, board-edge reference, stackup requirement — and that glyph
  capture discards the constraint. **Which of the 1,125 nodes goes to which
  destination is undetermined.** The 181 carrying a number and a unit are the
  tractable subset; the remaining 944 may be genuine annotation. *Decider: spec
  author, needs review; requires a classification pass over the 1,125 nodes.*

---

## 9. Acceptance

**Every condition is measured on the candidate, not projected.** DBV2-R2 is
mandatory and is not traded against any other requirement; where R2 and R3 conflict,
R2 wins and R3 is satisfied by other means.

> **TWO VERDICTS, AND EVERY CONDITION BELONGS TO EXACTLY ONE.** Each condition carries a
> **NATIVE** or **DOWNSTREAM** marker, and the rule is the one §12.32 drew for condition
> 11:
>
> - **NATIVE** — gradeable on **authored fixtures in an empty store with zero imports.**
>   These constitute **DBV2 sign-off**, and *all* of them can be run before a converter
>   exists. **A DBV2 candidate is accepted or rejected on the NATIVE set alone.**
> - **DOWNSTREAM** — source fidelity, refusal accounting and bulk replay. These grade the
>   **catalog-onboarding** unit against this specification's shape. **A DOWNSTREAM failure
>   does not reopen DBV2's verdict.**
>
> **The test for which marker a condition takes:** could a designer do this on a Datum
> that had never seen a KiCad file? If yes it is NATIVE, and the condition must be written
> so it can be.

Conditions 1–6 are designer-behavior checks. A candidate that passes only the
numeric conditions has not met this specification — that was revision 0's defect
(§12.2).

### 9.1 Population and usability

**A designer completes an ordinary board without leaving Datum for assets.**

**The capture bar is STAGED, and the two stages prove different things.** Owner's
governing rule: **capture as much as possible; the shipped count emerges from rework
and curation.** So capture is graded on identities captured, not on what survives
curation, and the two are never summed into one number.

1. **[DOWNSTREAM]** **Interim milestone — availability floor. THIS condition is the proof
   of the net picker-visible gain, by the ACTUAL import-and-reopen run and by nothing
   else** (owner-directed 2026-11-26). At least **10,001 additional distinct picker-visible
   footprints against the 3,144 baseline** — **13,145 distinct footprints visible in the
   ordinary picker after import and reopen.** Distinct by native UUID, zero duplicates on a
   repeated run.

   **Not interchangeable with condition 2, which asserts a different count in a different
   state:** condition 2 requires **15,001 active CAPTURED footprint identities in the
   store**, and **capture is not visibility** (§9.1's three states are reported separately
   and never added). *An asset can be captured and not yet visible; this condition is
   satisfied only by what a designer can actually find.*

   **No benchmark fixture, projection or converter-acceptance count substitutes for the
   run** — including condition **9N**'s **13,658**-identity measurement fixture, which
   asserts nothing about availability and whose magnitude sits between this condition's
   13,145 and condition 2's 15,001, making it mistakable for either. **6,541 through-hole candidates reported separately** so a
   through-hole shortfall cannot hide inside an SMD surplus. **This is a checkpoint,
   not the requirement.**

2. **[DOWNSTREAM]** **Capture objective — at least 15,001 distinct native footprint identities in DBV2
   shape.**

   **This bar is stated in database terms and is answerable without the converter's
   refusal list.** It asks how many native footprint identities the store holds in DBV2
   shape, each traceable to one source locator, reported per destination kind. **It is
   not a function of which converter fixes land**, and nothing below may be read as
   making it one — a bar whose value depends on the yield of the work it grades anchors
   nothing (CLAUDE.md's acceptance-bar rule).

   Against a 15,416-file source corpus, 15,001 is 1,343 above the 13,658 the current
   converter accepts. **That comparison is context for the import unit, not a term in the
   bar.**

   **Counting unit:** a distinct **native footprint identity** (UUID), each traceable
   to exactly one source locator. Two identities from one source file count once; one
   identity claimed by two source files is a defect, not a surplus.

   **Three states reported SEPARATELY and never added together:**

   | state | what it asserts | how it is counted |
   |---|---|---|
   | **captured** | the asset exists in DBV2 shape with its source fields carried (§3.9) | count of native identities, plus every source file accounted for as captured or refused-with-cause |
   | **picker-visible** | a designer can find and select it after a reopen | count of identities reachable through the ordinary picker |
   | **engineering-supported** | it places, renders, resolves its pad map, and its special semantics survive DRC and output | count per capability, with the net-tie and courtyard cases of §9.5 cond. 29 and 30 graded explicitly |

   **Baseline survival is reported, not assumed.** Every one of the 3,144 installed
   identities is accounted for as retained, superseded with its successor named, or
   **lost** — and lost identities are listed individually. A net gain that hides
   baseline losses does not pass.

   **One measured fact belongs here because it is about DESTINATION KIND, which is a
   schema matter rather than a converter matter.** §3.3 assigns graphic assets to their
   own kind, so a file that imports successfully as a **logo** does not increment the
   **footprint** count. Any count of "footprints" that includes graphic assets is
   measuring the wrong thing, whatever the converter does.

   Measured 2026-11-25 over the padless cohort: of the **236** source files containing no
   `(pad` node at all, **92 are named `*Logo*`** — KiCad-Logo 28, OSHW-Logo 24, six each
   of FCC, UKCA, CE, ESD, RoHS and WEEE, plus 4 singletons — and **all 92 sit in the
   padless refusal cohort** that fix #1 unlocks. Under §3.3 every one is a **graphic
   asset**.

   **R33's refusal is applied BEFORE any destination is assigned**, because a refused
   class has no destination. An earlier version of this table assigned all 87
   `np_thru_hole`-only files to footprints and left two padless panelization files
   unclassified — both wrong, since 29 of those 31 sit inside those two cohorts
   (§12.31).

   | measured cohort | count | destination kind |
   |---|---:|---|
   | **`Panelization.pretty`, refused as a class (R33)** | **31** | **none** — 27 `np_thru_hole`-only, 2 no-pad, 2 SMD (the baseline jumpers) |
   | source files with no `(pad` node at all | 236 | — |
   | less the 2 panelization | **234** | — |
   | of those, named `*Logo*` | **92** | **graphic** (§3.3) — never counts toward the footprint bar |
   | of those, destination kind **NOT YET ASSIGNED** — 115 further `Symbol.pretty`, 19 `Calibration_Scale`, 7 `Heatsink`, 1 `Battery` | **142** | **open** |
   | pads present, all `np_thru_hole` | 87 | — |
   | **less the 27 panelization** | **60** | **footprint** — real mounting hardware with non-plated holes |

   **That is the whole of what this condition needs, and it is a measurement rather than
   a forecast.** Of the files a padless fix would otherwise admit, **29 of R33's 31
   refusals fall inside these two cohorts** — 2 in the no-pad 236 and 27 in the
   `np_thru_hole`-only 87 — and **the other 2 fall in neither**, being the SMD baseline
   jumpers, which carry pads and are therefore in neither padless cohort. An earlier
   sentence assigned all 31 to this cohort; **29 overlap, 2 do not.**

   **The 60 is a measured count, not an upper bound** — an earlier sentence called it
   *"at most 60"*, which was wrong in the direction that understates the footprint yield.
   **60 `np_thru_hole`-only non-panelization files are footprints**, definitely and not at
   most.

   **The open quantity is the 142, and the range is 60 to 202.** The 142 are the
   **unclassified remainder after the 92 logos were already removed** — 236 − 2
   panelization = 234, − 92 logos = 142 — so **none of the 142 is a known logo and the 92
   must not be subtracted twice.** Every one of the 142 can only *add* to the footprint
   count or to the graphic count, so the floor is **60 + 0 = 60** and the ceiling is
   **60 + 142 = 202**.

   > **A revision summary gave this range as 60–110, which subtracted the 92 a second
   > time** (§12.33). The sequence matters and is stated here so it cannot recur: subtract
   > panelization, then logos, and what remains is unclassified — not a pool still
   > containing either.

   **This arithmetic establishes POSSIBLE CLASSIFICATIONS, not yield.** Actual importer
   yield requires a run (§9.5 stage two).

   **Active and retired identities are counted separately.** A retired revision retained
   so a pinned board still resolves (§9.3 condition 16) is **not** an active admitted
   footprint identity and must never be counted toward an availability floor. Every count
   in this condition is **active admitted identities**; retained-for-pinning revisions are
   reported in their own column.

   #### The 13,145 floor, with its arithmetic shown

   The interim floor in condition 1 is a **visible-after-reopen** count, and it is not the
   same as a count of additions. R33 **retires two installed assets**, so:

   | quantity | count |
   |---|---:|
   | installed baseline footprints | 3,144 |
   | **retired** — `MouseBite-Slot-Jumper_01005`, `MouseBite-Slot-Jumper_0201` (R33) | **−2** |
   | **retained** baseline identities | **3,142** |
   | **newly visible** required to reach the floor | **+10,003** |
   | **final visible after reopen** | **13,145** |
   | **net gain** against the 3,144 baseline | **+10,001** |

   **So "10,001 additions" and "13,145 visible" are consistent only once the two
   retirements are counted**, and 10,003 new identities are required rather than 10,001.
   **Four counts are reported separately and none substitutes for another: retained,
   retired, newly visible, and final visible after reopen.** A report giving only a net
   gain hides whether a retirement or a loss produced it.

   **No shortfall figure is stated here, and that is deliberate.** An earlier revision
   computed one — 14,942, a 59-to-203 range — anchored on §12.5's 15,034, which this same
   specification marks as a **projection rather than evidence** (§11) and separately
   identifies as having **miscounted graphic assets as footprints** (§12.15). Arithmetic
   built on a withdrawn anchor is weaker than no arithmetic. **And a shortfall is campaign
   status, not an acceptance criterion:** a condition states what must be true, not how
   far a current forecast falls short. Any shortfall estimate belongs to the import unit
   with the rest of the yield planning (§12.16).

   **The logos stay in the source-capture total.** Capture is graded over all 15,416
   source files; what changes is which destination kind each increments. §9.1 therefore
   reports **per destination kind**, and a graphic asset is never counted toward the
   footprint bar.

   **Which converter fixes would close the gap is the IMPORT UNIT's problem, and this
   specification deliberately does not answer it.** An earlier revision carried the
   candidate-fix arithmetic here — the remaining printed tail, which causes to attack,
   how many each might yield — and that made a database acceptance bar a function of
   converter-fix selection. **That was the V1 failure mode relocated to the acceptance
   layer**, and the forecasts are withdrawn from this section (§12.16). They are recorded
   as **input to the import unit** in the design record and tracker, where they are
   actionable.

   **What stands here:** the bar is 15,001 native footprint identities, reported per
   destination kind, and **only a measured post-import count satisfies it.** No forecast
   in or out of this document is evidence for it, and this specification makes no claim
   about whether the bar is reachable — that is the import unit's to demonstrate.

   **The ceiling is an evidence gap, not a limit.** Printed census rows sum to 1,754
   against an authoritative 1,758; the four unprinted causes are **unexamined**, not
   proven unreachable. A claim that 100% is impossible requires re-running the census
   without the top-45 truncation.

3. **An ordinary footprint places end to end, fiducials included.** A Part record
   binds a symbol to a footprint with an MPN; the designer places it from the schematic,
   it carries to the board, and the pad map resolves. v1 holds **zero** Part records, so
   this is a from-zero check.

   **3N — [NATIVE].** The Part, symbol, footprint and board are **authored**, not imported.

   **A fiducial is graded here, not under condition 4.** §3.3 makes fiducials ordinary
   footprints because they carry copper and have a real manufacturing function.
   **A designer authors a fiducial — one unnamed circular copper land with a clearance
   override — places it, and it renders.** That is the native capability, and it is
   demonstrable on a Datum that has never seen a KiCad file.

   **Clearance is the OBSERVED FIRST REFUSAL, not the whole blocker** — measured across
   `Fiducial.pretty`, 2026-11-25:

   | member | pads | what it needs |
   |---|---|---|
   | 9 of 10 | one unnamed `smd circle` carrying `(clearance …)` | §4.12a clearance policy |
   | **`Fiducial_Cross_1.5mm_Mask2mm`** | an unnamed `smd circle` with `(clearance 0.975)` **and** an unnamed `smd custom` pad with `(clearance outline)`, `(anchor circle)` and `(primitives …)` | clearance policy **plus** §4.12c/§4.12d — the unnamed custom copper land |

   The converter refuses at the first guard it reaches, so clearance is what the census
   *observes*; the cross additionally requires the unnamed-custom-pad rule, which the
   converter handles on a separate path. **A clearance fix alone recovers 9, not 10.**

   > **3D — [DOWNSTREAM].** That the `Fiducial.pretty` family **imports** — all ten, with the
   > cross exercised explicitly, and *"clearance fixed"* not accepted while the cross still
   > refuses — is **catalog-onboarding** acceptance (§12.33). **DBV2 is signed off on the
   > authored fiducial above**; the corpus family is the importer's to deliver.

4. **A zero-copper asset and a hole-only asset each place — two cases, not one.**
   **A copper fiducial does NOT demonstrate this**, because §3.3 makes fiducials
   ordinary footprints. Required: (a) a true zero-copper graphic asset — no `(pad`
   node at all, one of the measured 236 — places, renders on its target surface, and
   is absent from BOM and position output; (b) a hole-only mounting footprint — pads
   all `np_thru_hole`, one of the measured 87 — places with its mounting holes intact.
   **4N — [NATIVE].** Both assets are **authored**: a zero-copper graphic with no pad of any
   kind, and a hole-only asset whose pads are all non-plated. Each stores, is found,
   places and renders; the graphic is absent from BOM and position output **by kind**; the
   hole-only asset keeps its mounting holes. **A fiducial does not satisfy this
   condition** — it carries copper, so it is condition 3's business.

   > **4D — [DOWNSTREAM].** *"Report actual import results with any remaining refusal causes"* —
   > since removing the `convert.rs:50` guard leaves later guards able to refuse — is
   > **catalog-onboarding** acceptance, as is any count drawn from the measured 236 and 87
   > (§9.1, §12.33).

### 9.2 Designer workflows the schema exists to serve

5. **[NATIVE]** **BOM projection, and an Entity sibling is not automatically an alternate.** From
   one resolved model, produce **both** IPC-2578 encodings — grouped, and one row per
   reference designator — with an as-of date wherever cached commercial data appears
   and no export script.

   **Required case — eligibility first, then preference, and the ordering is the test.**
   One Entity with **five** Parts, and the conditional case adds a sixth:

   | Part | `qualification_state` | `preference_rank` | `deprecated_preference` |
   |---|---|---:|---|
   | A | `approved` | 3 | 0 |
   | B | `approved` | 2 | 0 |
   | C | **`disqualified`** | **1 — the SOLE best rank** | 0 |
   | D | `approved` | 2 | **1** |
   | E | `approved` | **null** | 0 |

   **C holds rank 1 alone**, so an implementation that ranks before filtering returns it
   **first** and fails **predictably** — not intermittently, and not depending on a sort's
   stability. A fixture where the disqualified Part shares its rank, or ranks low, lets
   that defect pass.

   - **Eligibility is established first.** The BOM lists **A, B, D and E**. C remains in
     the library and appears as an alternate **nowhere** in either encoding.
   - **Preference orders the eligible, and the full order is asserted: B, D, A, E.**
     - **B before D** — same rank 2, and `deprecated_preference` is the **tiebreak**: a
       deprecated Part never outranks a non-deprecated one at equal rank.
     - **A before E** — **null sorts after every explicit rank**, so unranked is *last*,
       not *first* and not *best*. An implementation treating null as 0 returns E first
       and fails.
   - **Negative control, and C's sole rank 1 is chosen to produce it:** **a rank-1
     disqualified Part must never be promoted.** An implementation that sorts by
     `preference_rank` and takes the top entry returns **C** and fails — which is how a
     banned part reaches a purchase order.
   - An implementation that treats every Entity sibling as an alternate also fails, on A,
     B **and** C.

   **And the same `conditional` Part is graded in BOTH directions, on two designs**
   (§4.6). Add Part **F**, `qualification_state = conditional`, with a
   `qualification_condition` the design can resolve — the minimum-layer-count predicate of
   §4.3 is the reference fixture. **F, not D: D is already the deprecated approved
   alternate above**, and reusing the letter made the two cases read as one:

   | design | expected |
   |---|---|
   | **qualifying** (satisfies F's condition) | F appears **as an approved alternate**, ordered among the eligible by rank, and the BOM line **carries the satisfied condition** |
   | **non-qualifying** | F is **absent from the alternates** and present in the **excluded set with the unmet condition named** |
   | condition **not evaluable** | F is **not eligible**, and the BOM records *"condition not evaluable"* — fail-closed, never treated as satisfied |

   **Negative controls, and both are failures a one-design test would pass:** an
   implementation that admits F in the non-qualifying design, **and** one that silently
   omits F rather than reporting it excluded — because *"no such part"* and *"that part
   needs a 4-layer board and yours has 2"* are different answers to a designer.

   **A satisfied condition confers eligibility, never preference:** F does not outrank
   unconditionally-approved B on the strength of its condition being met.

6. **[NATIVE]** **Purchasing identity is graded on EVIDENCE, and the same string must both pass and
   fail.** R17 forbids *inference*, not a particular spelling, so a rule keyed on the
   string is wrong in both directions.

   **Required case, run twice with one identical MPN string that is also a symbol
   name:**
   - **Accepted** when it carries independent corroborating evidence — the Part stores
     the MPN with `mpn_basis` recording that corroboration.
   - **Refused** when the only warrant is the symbol name itself. **Automatic promotion
     from a name is the thing refused**, not the characters.

   A Part authored with an MPN carries its basis; a corroborated Part carries its
   corroboration. Part-like names with no evidence are stored as **candidates**, in a
   field that cannot be mistaken for an MPN. Negative control: attempt the
   name-only promotion and observe the refusal, then supply evidence for the **same
   string** and observe acceptance. An implementation that refuses on string equality
   fails this condition.
7. **[NATIVE]** **Simulation.** A Part carrying a subcircuit model exports a netlist in which
   the **node order matches the model's declared positional map** — verified on a
   device whose ordering is asymmetric (a BJT, C-B-E), so a wrong order is
   detectable. Model source, parameters, corner variant and enable flag round-trip.
   `has_simulation_model` is **not** evidence for this condition.

### 9.3 Performance, size and integrity

8. **[NATIVE]** **DBV2-R2.** A derived human latency ceiling and a derived AI throughput floor,
   each with its derivation, representative evidence, configuration, limits and
   product rationale per PM051. Candidate basis for the human figure is the
   perceptual threshold for "instant" (order 100 ms), **to be confirmed, not
   assumed.** A ceiling rounded up from the measurement is an after-the-fact
   artifact, not a derivation.
9. **Query measurements — two identifiers, because "full corpus scale" is not reachable
   from an empty store.**

   **9N — [NATIVE]. A REALISTIC, REPEATABLE performance test of the native DBV2 library**
   (owner-directed 2026-11-26). Scale is a ROW COUNT, not a provenance — §5.2 already
   treats corpus size as a scale parameter, naming 3,144 against 13,658 and refusing to
   call the ratios speedups *precisely because the populations differ in size.*

   **REUSE EXISTING FOOTPRINT DATA in preference to synthesising it.** Real footprint
   geometry and metadata already exist in native form, and reused data is **realistic by
   construction** where generated rows have to be argued into realism. **Synthesis is the
   fallback, used only for whatever the existing data cannot supply, and the measurement
   says which rows came from where.**

   **REPEATABLE means the fixture is reconstructible and the run can be re-measured and
   compared** — which is what the pinned counts below are for. A figure from a fixture
   nobody can rebuild is not a performance test; it is an anecdote.

   > **Fixture construction and work packaging belong to the IMPLEMENTATION TEAM** and are
   > not specified here (§8 H-18). This condition fixes **what must be true of the
   > fixture**, not how it is built.

   So the measurement populates the store to:

   - **a pinned row count: exactly 13,658 footprint identities**, the scale §5.2's
     figures were taken at, so the historical comparison is like-for-like rather than
     approximately so;
   - **a pinned match count: the anchor returns exactly 1,099 rows — 8.0% selectivity**,
     reproducing §5.2's measured anchor. **This clause is load-bearing: 13,658 identical
     generated assets would make every index measurement meaningless**, so the fixture
     states its distribution and **both counts are asserted before any timing is taken.**

   **Three timed workloads, each stated as its NATIVE DBV2 query, because the §5.2 figures
   were taken on a prototype whose schema is not this one.** The returned fields are what
   decide whether the index is covering, so each workload names them.

   **The identity the Rust API returns is `asset_uuid`** — `footprint_meta` is keyed
   `(asset_uuid, revision_digest)` (§4.3), so a lookup yields asset identities, not row
   ids.

   **ALL THREE WORKLOADS ARE RESTRICTED TO THE WORKSPACE-SELECTED REVISION, and the
   restriction is part of the measured query.** `footprint_meta` is keyed per revision and
   **retains superseded and retired revisions** — retirement is a visibility change, not a
   deletion (§6.2, §9.1) — so **an unrestricted query reads revisions the workspace does
   not select.** Each workload therefore returns **exactly one row per asset: that asset's
   workspace-selected revision**, and:

   - **the restriction is INSIDE the timed path.** It is a cost of answering the question
     a designer actually asked, so excluding it measures a query no caller can issue;
   - **if an implementation answers from an already-resolved projection** — a materialized
     view, a cached selection table, a resolver-held snapshot — **the measurement names it
     and states whether resolving it is in the timing.** Resolution counts **unless** the
     projection is genuinely persistent and incrementally maintained, in which case the
     measurement says so and **reports the maintenance cost separately.** *An unnamed,
     pre-warmed projection makes the figure unreproducible and flatters it.*

   | workload | native DBV2 query, restricted to selected revisions | fields materialized | plan must show | §5.2 historical |
   |---|---|---|---|---|
   | **index-only** | `mounting_technology='smd' AND pad_count=2`, selecting `asset_uuid`, one row per asset at its selected revision | **`asset_uuid` only** | **covering** use of §4.4's `(mounting_technology, pad_count)` index for the predicate, touching **no `footprint_meta` table page** | 0.455 ms |
   | **row-fetching** | same predicate and restriction, selecting `asset_uuid`, `name`, `package_code` | those three — **neither `name` nor `package_code` is in that composite index**, so the plan **must** fetch table rows | index **seek plus a row fetch** | 1.08 ms |
   | **enumeration** | no predicate, same restriction, selecting `asset_uuid`, `name`, `mounting_technology`, `pad_count`, `package_code` | those five | a **full pass over the selected revisions** | 13.78 ms |

   > **The selector is `workspace_heads`, and it already exists.** Governed
   > `SHARED_LIBRARY_ASSET_SPEC.md` §9.B defines it as carrying the **exact selected
   > revision**; **§7.2 of this document** lists it as continuing to govern pending
   > assessment; and the live Rust schema declares it at `library_store/schema.rs:34`. Each
   > workload joins it on **`asset_uuid` and `revision_digest`**. *Revision 38's phrase
   > "the caller's workspace head" is withdrawn as undefined — the relation's actual name
   > is used instead.*
   >
   > **The join does not cost the covering lookup — established by the INDEPENDENT
   > REVIEW's SQLite fixture.** Joining on both columns **preserved the covering-index
   > lookup on `footprint_meta`** and added a **separate lookup on `workspace_heads`.** So
   > the index-only workload's plan assertion holds as written, and the join appears in the
   > plan as its own lookup rather than degrading the first.
   >
   > **That fixture establishes FEASIBILITY, not performance.** It is a query plan, and
   > **the Rust-path cost of all three workloads remains UNMEASURED** — which is the whole
   > debt 9N exists to discharge. *The plan tells you the index can be used; only 9N tells
   > you what using it costs.*
   >
   > **What remains open is a redesign question, not a missing mechanism: §8 H-19 — how
   > DBV2 uses or replaces `workspace_heads`**, to be assessed **before** any new selector
   > is proposed. 9N is measurable against the relation as it stands.

   **CONTROL — a retained older revision that the filter must NOT match.** **The control
   asset is ONE OF THE 13,658**, not an addition to them: it has **two retained revisions**
   — an **older two-pad SMD** revision and a **current four-pad** revision — so the store
   holds **13,659 `footprint_meta` rows while `workspace_heads` selects 13,658**, and
   **only the historical revision accounts for the extra row.** The pinned counts are
   counts of **selected** identities and matches, and they do not change. Then:

   | assertion | the defect it catches |
   |---|---|
   | **the two-pad anchor EXCLUDES that asset** — the match count stays **exactly 1,099** | a query missing the revision restriction, which would match the superseded two-pad revision and **inflate 1,099** |
   | **enumeration returns that asset's CURRENT revision exactly once** — not twice, not the old one, and the identity count stays **exactly 13,658** | the same omission in the scan, which would return the asset **once per retained revision and inflate 13,658** |

   > **9N's 13,658 is a MEASUREMENT SCALE and is not evidence for any population
   > commitment.** The two commitments belong to two different conditions and must not be
   > merged:
   >
   > | count | condition | state asserted |
   > |---|---|---|
   > | **13,145** distinct footprints, net **+10,001** | **condition 1** | **visible in the ordinary picker** after import and reopen |
   > | **15,001** footprint identities | **condition 2** | **active and CAPTURED in the store** — not a visibility claim |
   > | **13,658** selected identities | **9N** (this condition) | **a benchmark fixture scale** — asserts nothing about either |
   >
   > **The net +10,001 picker-visible gain is proven only by the actual import-and-reopen
   > run under condition 1.** *A reader who sees 13,658 here and infers a population target
   > was demonstrated has confused a benchmark fixture with a delivery — and 13,658 sits
   > between 13,145 and 15,001, so it can be mistaken for either.*

   **This is why the two pinned counts are the detector and not merely the scale.** Both
   assertions are *count* assertions on figures already required, so a missing restriction
   does not produce a wrong-looking query — **it produces a fixture that fails its own
   pre-timing assertions**, before any measurement is taken: an unrestricted enumeration
   returns **13,659** against a required 13,658, and an unrestricted anchor returns
   **1,100** against a required 1,099. *And the control's revision is a **two-pad to
   four-pad** change specifically — the asset's history goes two then four — because a
   revision that alters an **indexed predicate column** is the one an unrestricted query
   gets wrong, where a revision changing `name` would slip through both counts.*

   > **The prototype SQL is retained as HISTORICAL EVIDENCE only** (§5.2): `fp_meta`,
   > `mounting`, `id` and `drilled` are that store's names, and **`drilled` is not a
   > `footprint_meta` column in this specification.** The native equivalents above use
   > `mounting_technology`, `pad_count`, `name` and `package_code`, which exist for the
   > reasons §4.3's basis register gives — **no field is added to this schema in order to
   > reproduce a benchmark.** A benchmark that required one would be dictating the
   > redesign, which is §11 rule 8 in a new costume: the measurement would be choosing the
   > model.
   >
   > **What carries across is the SHAPE of the comparison, not the column list** — an
   > index-only lookup against a row fetch at one scale — and that is why each workload
   > asserts its **query plan** rather than only its time. The §5.2 column is a reference
   > point for order of magnitude, **not a pass threshold** (H-6 holds the thresholds).

   **The enumeration workload is R2's AI-throughput vehicle and its unit is stated:
   sustained ROWS PER SECOND** over the full 13,658-row metadata scan, median of at least
   20 repetitions, reported with min and max. *A latency figure answers the human half of
   R2; only a sustained rate answers the agent half, and R2 binds both.*

   Also: typed-column filter against the key-value `properties` path; **each §4.4 index
   exercised by the query it exists for, with its plan recorded** — a claimed-fast query
   whose plan shows no index use is a failure, not a slow pass; single-asset open
   compressed against uncompressed; **all three workloads cold-cache and warm-cache.**

   **What 9N actually owes is the RUST PATH.** §5.2 closes by stating that every figure in
   it is a Python harness against SQLite and that **the Rust-path cost is UNMEASURED, with
   no bound claimed in either direction.** 9N is the measurement that discharges that,
   which is why it cannot be deferred to an importer.

   > **This is why condition 9 is not moved downstream.** DBV2-R2 is **MANDATORY** and
   > **9 is its only measurement vehicle** — conditions 8 and 10 grade against thresholds
   > but take their numbers from here. Move 9 to §9.5 and a candidate becomes acceptable on
   > the native list with **zero performance evidence**, while the §9 preamble decides
   > acceptance on that list alone.

   > **STATUS: UNMEASURED, and owed by qualification rather than blocked.** 9N must be
   > demonstrated through the **implemented native Rust path** with a reproducible fixture
   > meeting the pinned counts and carrying the control below. **Fixture construction and
   > work packaging are implementation-planning matters, not specification decisions** —
   > earlier revisions carried this as an open owner scoping question (H-18), which was a
   > miscategorisation and is resolved. **The numbers 9N produces are graded against H-6's
   > thresholds, which remain underived.**

   **9D — [DOWNSTREAM].** Re-measure the same three workloads on the **converted
   catalog** and confirm the native proxy held.

   **The tolerance is established BEFORE 9D runs, and it is derived from 9N rather than
   chosen.** 9N reports each workload's median with min and max over its repetitions;
   **the band is 9N's own observed spread**, and 9D's acceptance band is recorded in
   9N's results **before the converted catalog is measured**. A tolerance picked after
   seeing 9D's numbers is an after-the-fact artifact, which is the defect PM051 names and
   §12.1 already caught once on R2's ceiling.

   **A divergence beyond the band opens an INVESTIGATION, and does not assign a cause.**
   An earlier version of this clause said *"the fixture is the defect, not the store"* —
   that prejudged the answer. **At least three causes are live and the evidence
   distinguishes them:** the fixture's distribution was unrepresentative (compare
   selectivity and row count); the converted catalog differs structurally (compare the
   recorded query plans); or the store's performance depends on something neither
   population captured (compare cold against warm). **The cause is named only after the
   plans and distributions are compared, never from the timing alone.**
10. **[NATIVE]** **DBV2-R6.** Measured bytes per asset for the whole projection against the stated
   budget. Anchors: 4.6 kB per asset measured in v1; 1.2 kB per object in Horizon.
11. **An authored 3D model reference round-trips with independent X, Y and Z scale — two
    identifiers.**

    **11N — [NATIVE].**
    Author a `Package` carrying a model reference with offset, rotation and a
    **non-uniform** scale — required fixture value **(0.95, 1.08, 1.0)**, because a
    uniform triple cannot distinguish a correct implementation from one storing a single
    factor. All nine authored values compare equal after store-and-reopen, and a reference
    that **does not resolve** is retained as a recorded fact rather than dropped. Every
    §4.3 column populated or explicitly null on the authored record.

    > **11D — [DOWNSTREAM]. The corpus half of this condition is NOT graded here.**
    > Whether the importer
    > *carried* those values from each admitted source declaring one — 10,361 of 10,514
    > candidates, the 7 non-unit-scale footprints, 7,354 of 14,817 dangling references, the
    > 496 multi-`attr` candidates — is **catalog-onboarding field fidelity** and belongs to
    > that unit's Phase A acceptance (§12.32). **DBV2 is responsible for the field existing
    > and round-tripping; the importer is responsible for filling it.**
12. **[NATIVE]** **Element identity (R9) — repeatability is necessary and NOT sufficient.**
    Rebuild the library twice **from the stored payload** — not from KiCad source, which is
    what "source" means at §3.1 and §6.1 and would make this condition ungradeable
    natively; condition 15 states the rebuild's inputs precisely as the payload and
    `asset_triage`. Element ids are identical and a board carrying overrides resolves every
    one. **Then exercise the cases same-input repeatability
    cannot reach:**
    - **an override on an element that is itself EDITED in the next revision.** Put a board
      override on **one specific silkscreen mark** — say, moved to copper per §4.2's UL94V0
      case — then **edit that same mark** in the next library revision (reposition or
      reshape it, not a neighbour), and confirm the override **still resolves to that
      occurrence** and not to another. *The earlier wording edited a different element —
      "the pad moves, the silkscreen mark stays" — which tests that an untouched element
      keeps its override, a weaker claim: identity is hardest to preserve across a change
      to the element itself.*
    - an override on an element that is **deliberately removed** — the override is
      **reported as orphaned**, never silently dropped (R13);
    - two **equal-looking occurrences** of the same primitive in one footprint — an
      override on one does not migrate to the other.
    An override that silently fails to resolve, or resolves to the wrong twin, is the
    failure R9 exists to prevent, and no identical-rebuild test detects it.
13. **[NATIVE]** **Instance deltas (R13).** Update an asset under a design with text and
    layer-reassignment overrides; overrides re-apply by element id, orphans are
    reported, and nothing is silently dropped.
14. **[NATIVE]** **Plasticity (R14).** An older reader loads an asset carrying unknown fields
    without failing, **edits a field it does know**, and writes the asset back with
    **every unknown field intact.** A reader that preserves unknown fields only on an
    untouched round-trip has not met R14.
15. **[NATIVE]** **Rebuild proof (R5) — and a graded verdict survives it.** Every §4.3 table, every
    §4.4 index and `search_documents` dropped and regenerated, byte-identical.

    **Required sequence, because an unchanged revision is where this breaks:** take a
    revision whose `origin` criterion is `pending`; grade it to `pass` with a basis;
    **confirm the revision's content digest is unchanged** (it must be — review alters no
    payload byte); then drop and rebuild every projection.

    - **That exact revision retains `origin_status = pass` and its `origin_basis`
      verbatim.** A rebuild that resets it to `pending` fails, and it is the failure mode
      a payload-only rebuild produces (§4.11).
    - The rebuild joins **both** authoritative inputs — payload and `asset_triage` — and
      a rebuild implemented from the payload alone must be shown to fail this condition.
    - **A `qualification` basis is populated BEFORE the rebuild, and both the literal
      basis and BOM eligibility survive it.** The current fixture creates only an
      `origin` verdict, so it can pass **without exercising qualification retention at
      all.** Required: author a Part whose `qualification_state` is set from an external
      value — `QualityHold` is the sharpest, since it maps to `unqualified` while the
      literal is retained — then rebuild and assert **both** that
      `qualification_state_basis` still contains the literal `QualityHold` **and** that
      the Part is still **excluded from BOM alternates.** A rebuild that preserves the
      state but loses the literal passes a column check and fails an audit; one that
      loses the state silently makes an ineligible Part eligible.
    - Every other triage criterion's state and basis survives identically.
16. **Re-import and revision semantics (R4, R12, R13) — TWO IDENTIFIERS, and the native
    one ends before any import.**

    **16N — [NATIVE].** Revision, pinning and retirement need **two authored revisions of
    one asset**, not a corpus:

    - author footprint revision **Rev_A**, place it on a board, and **pin** the board to it;
    - author **Rev_B** of the same asset — the "upstream change", authored rather than
      imported;
    - author a **separate local refinement** on a third asset;
    - **retire** an asset that a second board is pinned to — retirement is a native
      library operation, not an import outcome.

    Then reopen, and **the native test ends here**:
    1. the **pinned board renders Rev_A unchanged** (R12);
    2. **Rev_B is selectable** for explicit update;
    3. the **local refinement survives** — revision, content and triage record intact, not
       overwritten;
    4. **retirement preserves the second board's pin** — the retired asset is absent from
       the picker and **still resolvable from that board's pinned revision.**

    **That is R4's lifecycle claim, R12, R13 and retirement, all demonstrable from an empty
    store with authored fixtures and no converter.** 16N is part of DBV2 sign-off.

    **16D — [DOWNSTREAM], and bulk success is not enough.** A **full-corpus re-import
    into a populated store**: succeeds without a per-asset repair path, **creates no
    duplicates on repeat** — no second identity for one source locator, each asset shown
    once in the picker — and **names the disposition of the two baseline jumpers** (§9.1).

    **Plus the importer's own preservation test, because all three of the above can pass
    while a designer's work is overwritten.** Before the replay, the populated store must
    contain **an asset with a local refinement** and **a board pinned to that asset's
    earlier revision**, and the replay must carry an **upstream change to that same
    asset**. After the replay, verify:
    1. the **new upstream revision is available** for explicit selection;
    2. the **local refinement survives** — its revision, its content **and its
       `asset_triage` record** — and is **not** overwritten by the upstream asset;
    3. the **pinned board reopens with its original geometry** (R12).

    **This is 16N's assertion re-run against the importer rather than against authored
    fixtures**, and it is required because an importer that satisfies bulk success,
    deduplication and both jumper dispositions can still silently replace a refined
    revision. **16N proves the store's semantics; 16D proves the importer respects them.**

    > **16D's result does not affect 16N's verdict, and 16N does not require 16D to have
    > run.** An earlier version of this condition assigned bulk replay to onboarding and
    > then still instructed the tester to *"re-import the full corpus"* and fail the whole
    > condition if that run failed — which left DBV2's revision semantics graded by an
    > importer. **Bulk replay is the importer's proof; the revision semantics are DBV2's.**

17. **Shipment (§6.1, §6.2) — graded per shipped REVISION, not per asset, and TWO
    identifiers because half of it needs source that an empty store does not have.**

    **17N — [NATIVE].**
    - **Every revision in the shipped inventory carries an applicable `origin` verdict
      with a non-empty basis** (§4.11). An exact shipped revision is checked, not the
      asset in the abstract, because a pass recorded against one revision says nothing
      about the bytes actually shipped.
    - **An affirmative `pass` is required — nothing else ships.** Shipment is gated on
      the verdict *being* `pass`, not on the absence of a failure.
    - **Exclusion is proven, not assumed.** A revision whose origin verdict is
      **missing**, **stale** (recorded against different content), **pending**, **fail**
      or **`not_applicable`** is **absent from the release.** Negative control: construct
      one of each — **including `not_applicable`, which is the one an "absence of failure"
      gate would wrongly admit** — and show the release excludes every one.
    - **Closure resolution, in two steps and the positive one first.**
      1. **POSITIVE CONTROL: publish and reopen an ELIGIBLE footprint** — authored, with
         an affirmative `origin` pass, and with **its package and all its padstacks
         present**. The release **succeeds**, and after reopen the footprint resolves its
         package and every padstack. *Without this step a refusal-only test is satisfied by
         an implementation that refuses everything.*
      2. **Then exclude ONE required dependency** — the package, or one padstack — and
         confirm the release is **REFUSED**, not shipped with a dangling reference. **One
         dependency, not several**, so the refusal is attributable.

    > **The "zero s-expression payloads in `content`" half is moved to 17D, because in an
    > empty store it is TRUE BY CONSTRUCTION.** It would **pass vacuously**, which is worse
    > than failing — a vacuous pass reads as evidence. This is the same hazard class as the
    > `layers.rs:630` path excluded from condition 33: **a path that cannot exhibit the
    > defect reads as a pass.**

    **17D — [DOWNSTREAM].** Both halves that require source to have existed:

    - **Source bytes and importer tooling are absent from the release** — **zero**
      s-expression payloads in `content`, no import tooling shipped — measured on a release
      built from a store that **did** contain them, so the assertion has something to
      disprove.
    - **The picker is checked on BOTH sides after release and reopen** (§6.2) — one
      assertion alone is satisfiable by an implementation that is simply wrong in the other
      direction:
      1. **A repaired footprint appears exactly once.** Not twice (the stale refusal
         surviving beside the repair) and not zero times (over-suppression hiding the
         repair itself).
      2. **An unrelated UNREPAIRED refusal remains visible.** An implementation that
         suppresses refusals wholesale once source is dropped passes (1) and **fails (2)**,
         and that is the likelier defect — suppression is easier to over-apply than to
         apply precisely.

      **Not gradeable natively:** §6.2 defines *repaired* as refusal suppression keyed on
      **source locator and source-file fingerprint**, and an empty store has no source
      locators, no stale refusals to suppress, and no source payload to remove.

### 9.4 Contents and shape conditions

18. **Keepouts.** A footprint stores keepouts of all three kinds — copper-pour, route,
    placement — each carrying its asserted restriction set **and its layer span**
    (§3.4). A violation surfaces as a **warning** that is overridable and never silently
    passes.

    **18N — [NATIVE].** **Author** a footprint carrying one keepout of each kind with an explicit
    restriction set and an explicit layer span — the span expressed in **layer function
    and relative position**, not absolute board numbers (§3.4) — then store, reopen and
    rebuild the projections. **Every restriction kind and the full span survive all
    three**, and a violation surfaces as an overridable **warning** that never silently
    passes. **Required authored case: a mixed copper/non-copper span carrying five
    restriction kinds**, since a single-kind `CopperPourKeepout` would satisfy a weaker
    test.

    > **18D — [DOWNSTREAM].** The corpus baseline — **473 footprint-level zone declarations in 228
    > source files**, of which v1 can represent the restriction set in **2** — and the
    > `Sensor.pretty/SPEC_110-xxx_SMD-10Pin_20x20mm_P4.0mm.kicad_mod` specimen with its
    > `"F.Cu" "F.Adhes" "F.Paste"` span are **catalog-onboarding** acceptance (§12.33).
    > **A native keepout capability cannot be graded by counting KiCad zones**, which is
    > what an earlier version of this condition did. *The retired "1,352" figure remains
    > not the baseline: it counted `zone_connect` pad properties.*
19. **[NATIVE]** **Courtyard is modelled ONCE** (§3.4). `FrontCourtyard` / `BackCourtyard` do
    **not** appear as `FootprintDrawingLayer` variants anywhere in the native model, and
    no code path reads a courtyard back out of a drawings collection — the v1 defect was
    the same concept represented twice. Negative control: grep the native model for
    `CrtYd` and find nothing outside import/export boundary modules. **Courtyard
    *content* is graded by condition 31, not here**, because a courtyard is not always
    computed — 205 assets waive it.
20. **[NATIVE]** **Non-component assets.** A graphic asset and a sheet frame each install, carry a
    target surface and a rights record, and are excluded from BOM and position files
    **by kind** — verified by attempting to include one and observing the refusal,
    not by reading a flag. A sheet frame cannot be placed on a board.
21. **[NATIVE]** **Branding.** A footprint carrying a vendor mark in silkscreen emits **no** mark
    to fabrication output by default, and the mark is a separately addressable
    element whose output flag can be turned on.
22. **[NATIVE]** **Footprint annotation.** Footprint text carries layer, render intent, height,
    stroke width, alignment, mirroring and font family; a footprint-level dimension
    object round-trips. Verified by a footprint that expresses a **silk minimum
    feature width**, which v1 cannot represent at all.
23. **Fabrication constraints — two identifiers.**

    **23N — [NATIVE].** **Author, store and use each supported constraint type**: a
    footprint-level dimension object, a keepout carrying a named restriction kind, a
    board-edge reference, and a stackup requirement. Each round-trips, is queryable, and
    — where it claims to be machine-evaluable — carries the four elements §3.10 requires
    (typed magnitude, unit, comparison, feature references). **This is demonstrable with
    no source annotation in sight.**

    **23D — [DOWNSTREAM].** That the **181** source annotation nodes carrying both a
    number and a unit **convert** into those typed constraints rather than into text is
    **source classification and conversion**, and it belongs to catalog onboarding
    (§9.4A). **Partial even there:** the destination split is **H-11**, so 23D is graded
    only over the classes H-11 assigns and never over all 1,125.
24. **[NATIVE]** **Triage record.** `asset_triage` holds the `origin`, `obsolescence` and
    `legacy_process` criteria as rows, not columns; `footprint_meta.origin_status`
    is a rebuildable projection of it (condition 15); and a row with `state` in
    (`pass`, `fail`) and an empty `basis` is **rejected by the schema.**
25. **[NATIVE]** **Retention.** The retention figure is computed per **asset group** —
    an **authored** footprint plus its package plus its padstacks — and a
    per-footprint-file figure is shown to be low, demonstrating the §4.7 rule rather than
    asserting it. **No corpus is needed: one authored group with two revisions exhibits
    the ratio.**

### 9.4B The NATIVE sign-off list — runnable from an empty store

**This is the complete DBV2 sign-off set. Every entry is gradeable on authored fixtures in
an empty store with no converter in existence**, and **a DBV2 candidate is accepted or
rejected on this list alone** (§9 preamble).

**36 NATIVE identifiers.** Extracted from the numbered conditions, not maintained by hand
(§12.36):

| | native identifiers |
|---|---|
| **§9.1 population** | **3N** authored fiducial places · **4N** authored zero-copper and hole-only assets place |
| **§9.2 workflows** | **5** BOM projection incl. eligibility-then-preference and the conditional Part · **6** purchasing identity on evidence · **7** simulation node order |
| **§9.3 performance, integrity** | **8** R2's two derived numbers · **9N** query measurements at a stated row count and named distribution, Rust path · **10** R6 index budget · **11N** authored 3D model, nine values · **12** element identity incl. edited, removed and twin elements · **13** instance deltas · **14** plasticity · **15** rebuild proof incl. a graded verdict and a qualification basis · **16N** revision, pinning and retirement · **17N** shipment per revision with closure resolution |
| **§9.4 contents** | **18N** authored keepouts, all kinds and spans · **19** courtyard modelled once · **20** non-component assets · **21** branding not emitted · **22** footprint annotation · **23N** each supported constraint type · **24** triage record · **25** retention per asset group |
| **§9.5 shape** | **27N** per-primitive finding on an admitted asset · **28N** net-tie group stored and DRC-distinguished · **29** padstack shape incl. the chamfer pair and the authored unnamed land · **30** DRC lifecycle · **31N** four authored courtyard states · **32N** shared drawing preserves electrical identity · **33** withholding observable · **34N** authored adhesive deposit · **35N** an authored panel feature is REFUSED · **36N** search, description, tags · **37** resolved pin numbering · **38N** symbol and unit axes · **39** outline unchanged |

**19 DOWNSTREAM identifiers — not on the native list and not blocking sign-off:**
**1**, **2** (population targets), **3D**, **4D**, **9D**, **11D**, **16D**, **17D**,
**18D**, **23D**, **26**, **27D**, **28D**, **31D**, **32D**, **34D**, **35D**, **36D**,
**38D** — all graded against the catalog-onboarding unit, and **none of them reopens
DBV2's verdict.**

> **This index is DERIVED, and a stale index is a defect of its own.** An earlier version
> listed `11`, `32` and `35` as native and omitted `32N`, `35N`, `11D`, `32D` and `35D` —
> it had been written by hand and not re-extracted after the conditions were split. **Any
> change to a condition's identifier requires re-extracting this table and the §9.4A
> register**, and the comparison is mechanical: pull every `NN` / `NND` carrying a
> bracketed verdict from the numbered conditions and diff against these two lists.

### 9.4A Delegated checks — HANDOFF PENDING, and the population targets preserved

**Revision 29 and revision 30 moved checks out of DBV2's native verdict. Nothing has
received them.** The catalog-onboarding draft lives at
`.datum/scratch/dat-catalog-onboarding-requirements-9lr5/CATALOG_DATA_ONBOARDING_SPEC.draft.md`,
is **unratified**, is **gitignored** (§3.1), and is **another session's artifact** — so
this specification **cannot add a receiving clause to it**, and a delegation with no
receiver is a loss dressed as a boundary.

**What awaits receipt is NARROWER than "field fidelity", and the distinction matters.**
The onboarding draft **already owns corpus field fidelity in general.** What it does **not**
yet carry is the **revised denominator**, the **named fixtures**, and the **population
commitments** — the three things revisions 29 and 30 produced. **Native DBV2 remains
responsible for authoring, storing and using each supported constraint; source
classification and conversion results are onboarding's.**

**The handoff is therefore recorded as PENDING, with the register below**, so no delegated
item can be mislaid while the receiving document is out of scope. **An item in this table
is not DBV2's and is not yet anybody's.**

| delegated check | from | status |
|---|---|---|
| **re-measure 9N's three timed workloads on the CONVERTED catalog** — index-only, row-fetching and enumeration — and report each against the acceptance band 9N recorded **before** this run; a divergence opens an investigation comparing selectivity, row count and query plans, and names a cause only from that comparison | cond. **9D** | **unreceived** |
| **the picker checked on BOTH sides after release and reopen** — a repaired footprint appears **exactly once**, and an unrelated **unrepaired** refusal **remains visible**; plus zero s-expression payloads in `content` on a release built from a store that did contain them | cond. **17D** | **unreceived** |
| 3D model fidelity across admitted sources — 10,361 of 10,514, the 7 non-unit-scale files, 7,354 dangling refs, 496 multi-`attr` | cond. **11D** | **unreceived** |
| field fidelity on admitted assets of the relevant kind whose sources declare the field | cond. 26 | **unreceived** |
| **primitive-level drop findings** — the 51 files with 96 zero-length `fp_line` nodes, the 3 degenerate arcs | cond. **27D** | **unreceived** |
| **`tags` versus provenance on imported assets** — that moving `source-format:kicad` out of `tags` loses nothing | cond. **36D** | **unreceived** |
| the `Fiducial.pretty` family importing, all ten, cross included | cond. **3D** | **unreceived** |
| padless import results with remaining refusal causes, over the 236 and 87 | cond. **4D** | **unreceived** |
| the 473 zone declarations in 228 files, and the `SPEC_110-xxx` span specimen | cond. **18D** | **unreceived** |
| full-corpus bulk replay, no duplicates on repeat, both jumpers' disposition named, **plus the importer's own preservation replay — an upstream change against an asset with a local refinement and a pinned board, verifying the new revision, the retained refinement and its triage record, and the board's original geometry** | cond. **16D** | **unreceived** |
| R26's corpus cohort arithmetic reconciled against R33's 29 overlapping refusals | §3.3 | **unreceived** |
| the 31-refusal accounting and the 60–202 classification range | §9.1 | **unreceived** |
| **conversion of the 181 dimensioned source annotations into typed constraints** — partial, bounded by H-11's destination split | cond. **23D** | **unreceived** |
| the 39 `net_tie_pad_groups` source files importing with groups preserved | cond. **28D** | **unreceived** |
| the 205 `allow_missing_courtyard` files importing as `waived` with zero fabricated courtyards | cond. **31D** | **unreceived** |
| the adhesive 56 / 25 / 1 conversion, all three classes | cond. **34D** | **unreceived** |
| the 31 panelization sources refusing with a recorded reason, and both installed baseline jumpers' disposition named | cond. **35D** | **unreceived** |

| **repeat the search on the IMPORTED catalog** — the named must-appear and must-exclude results, over the converted library rather than authored fixtures | cond. **36D** | **unreceived** |
| **symbol and pin fidelity on admitted symbols** — keywords, datasheet, footprint binding, swap groups, decorations, alternates, with the denominator per field | cond. **38D** | **unreceived** |
| **recorded losses for every GROUP-BEARING source — 44 files, not the census's 12 first refusals; 10 of the 44 are panelization and report separately under 35D** | cond. **27D** | **unreceived** |
| the 434 signature groups / 4,260 symbols collapse regression | cond. **32D** | **unreceived** |

**Three of these are a REVISED DENOMINATOR rather than a new subject** — conditions **26**,
**11D** and **4D** restate fidelity the draft already owns, over the corrected population
(admitted ∩ right-kind ∩ source-declares-the-field). **The rest are named fixtures or
population commitments the draft has never held.**

> **One register row carried a FIRST-REFUSAL COUNT as if it were a population.** It called
> for findings on *"the 12 unsupported `group` assets"*. **12 is the census's first-refusal
> count for that cause** — the number of files whose *first* refusal was `group` — and
> measured over all 15,416 sources, **44 files carry a top-level `(group …)`**, of which
> **10 are `Panelization.pretty` and therefore refused under R33** on a different ground.
>
> **So 27D's downstream test accounts for all 44 group-bearing sources**, requires a
> **recorded finding wherever an ADMITTED asset loses group semantics**, and **reports
> refused sources separately** — the 10 panelization files refusing under R33 are not
> group-semantics losses and must not be counted as either. **A test written against 12
> would miss 32 group-bearing sources**, and this is the same first-refusal limitation
> that makes every yield figure here a projection (§11).

**Short references are sufficient in this register: the conversion PROCEDURES belong in
onboarding**, and reproducing them here would be the §12.24 contamination in a new place.

**THE TWO POPULATION TARGETS ARE PRESERVED HERE VERBATIM, because delegation is where a
target goes missing.** Both are **DOWNSTREAM**, neither is relaxed, and neither has been
demonstrated:

**Interim availability floor — 13,145 picker-visible footprints after reopen.** With
**exactly two** baseline retirements: 3,144 − 2 = **3,142 retained**, **+10,003 newly
visible** = **13,145 visible**, a **net gain of 10,001**. Four counts reported separately —
retained, retired, newly visible, final visible after reopen.

**Capture objective — 15,001 distinct ACTIVE captured footprint identities.** Active
admitted identities only; revisions retained so a pinned board resolves are **not** active
and never count toward either figure (§9.1).

**Neither target has been demonstrated by a DBV2 import, reopen and count**, and no
arithmetic in this document substitutes for that run.

### 9.5 Conditions on the reshaped import

These grade the import unit against this specification. They are here because a
shape requirement with no acceptance condition is prose.

> **NATIVE ACCEPTANCE AND IMPORT ACCEPTANCE ARE SEPARATE, AND CONDITIONS 36–38 CONFLATED
> THEM.** Owner-directed. Those three graded storage, search, editing and pin rendering —
> all **native database** capabilities — against **KiCad import results**, which makes
> DBV2 acceptance depend on a corpus conversion. That is the V1 failure mode at the
> acceptance layer in its last remaining form.
>
> **It also produced a direct counting conflict**, measured 2026-11-25:
>
> | condition | what it requires |
> |---|---|
> | **35** | all **31** `Panelization.pretty` sources are **refused** (R33) |
> | **36** | `description` and `tags` are populated across the corpus — and **all 31 of those panelization sources declare both fields** |
>
> **The 31 cannot simultaneously be refused and contribute to a field-coverage count.**
> Worse, **two of them are already in the 3,144-footprint baseline** —
> `MouseBite-Slot-Jumper_01005` and `MouseBite-Slot-Jumper_0201`, verified installed in
> the live store — so R33 does not merely refuse future imports of that class, it requires
> **removing two installed assets**, and §9.3 condition 16's baseline-survival reporting
> must name that disposition explicitly rather than record them as unexplained losses.
>
> **THEREFORE, in two stages and in this order:**
>
> **Stage one — NATIVE, on authored fixtures, no import involved.** Storage, editing,
> search (condition 36's named must-appear and must-exclude results, authored directly),
> pin rendering and decoration, the triage record, the basis invariants, and every §4.3
> column round-tripping. **A DBV2 candidate must pass stage one with zero imported
> assets.** If a capability cannot be demonstrated on an authored fixture it is not a
> database capability.
>
> **Stage two — IMPORT, graded separately and after.** Every source accounted for as
> admitted or refused-with-cause. **Field fidelity is graded over the intersection of
> three sets: assets that were ADMITTED, of the KIND the field belongs to, and whose
> SOURCE DECLARES that field.** A refused panelization source is not a missing
> `description`; a graphic asset is not a footprint (§9.1 condition 2); and a source that
> never declared `ki_fp_filters` is not a fidelity failure. The denominator is stated with
> every fidelity figure. And the disposition of the two baseline jumpers is named
> (§9.1).
>
> Conditions 36, 37 and 38 below are **stage-one conditions on authored fixtures**; their
> corpus figures are *sufficiency evidence that the field is worth having*, never the
> test's input.

26. **[DOWNSTREAM]** **Field fidelity on ADMITTED assets, not only on the yield** (§3.9) — **a
    CATALOG-ONBOARDING condition, not a DBV2 one.** Body dimensions, body height,
    IPC/standards/process basis, `models_3d` and the full `attr` token set are populated
    wherever the **admitted source of the relevant kind declares them**, or carry an
    explicit recorded finding, with the denominator stated per figure (§9.5 stage two).

    > **An earlier version said a catalog meeting the count with these fields empty
    > *"fails this specification."* WITHDRAWN** — that made a DBV2 acceptance decision
    > contingent on a corpus-conversion result, which is the dependency §9.5's two stages
    > exist to break. Empty fields fail the **catalog's own** Phase A field-fidelity
    > acceptance; **DBV2's verdict does not move.** DBV2 is accepted on whether the fields
    > exist, are typed, round-trip and are queryable (condition 11).
27. **Refusal granularity** (§4.11) — **two identifiers.**

    **27N — [NATIVE].** DBV2 must be able to express *"admitted, with a named primitive
    dropped"*: author an asset, record a per-primitive `asset_triage` finding against it,
    and both the asset and the finding survive a reopen and a projection rebuild. DBV2
    states that an asset is refused only when **unrepresentable as a whole.**

    > **27D — [DOWNSTREAM]. Which primitives a converter drops, and the instruction to
    > drop rather than refuse, are catalog-onboarding decisions** — the 51 files carrying 96 zero-length `fp_line`
    > nodes and the 3 with degenerate arcs are that unit's negative control, not DBV2's
    > (§12.32). This specification does not instruct an importer on which primitives
    > qualify.
28. **A net tie's declared pad group is CARRIED, not just noted** (§4.11, §4.12).
    Recording a finding while dropping the tie group loses the one piece of data that
    makes the asset electrically correct, so this condition has two levels and they are
    reported separately.

    **Specimen, and it is required:**
    `/usr/share/kicad/footprints/NetTie.pretty/NetTie-3_SMD_Pad2.0mm.kicad_mod`, which
    declares at line 59 `(net_tie_pad_groups "1, 2, 3")` and at line 58
    `(attr exclude_from_pos_files exclude_from_bom allow_missing_courtyard)` — so the
    same three-pad specimen exercises the tie group, the three-token `attr` loss of
    §3.9, and the courtyard waiver of condition 31 at once. Measured: **39 corpus files
    declare `net_tie_pad_groups`.**

    **28N — [NATIVE], and it is two levels.**

    **(a) Stored** — **author** a footprint declaring pads 1, 2 and 3 as an intentionally
    connected group. The group is **typed data** on the footprint, not three unrelated
    pads plus a comment, and it survives reopen and rebuild.

    **(b) Engineering-supported** — **DRC distinguishes the declared intentional
    connection from an accidental short**: a short across pads 1–3 raises no violation,
    while an otherwise identical short across two pads *not* in a declared group still
    does. Negative control required; a DRC that suppresses shorts inside any footprint
    passes (a) and fails (b).

    **28D — [DOWNSTREAM].** That the **39** corpus files declaring `net_tie_pad_groups`
    import with their groups preserved — and that an `unsupported_source_feature` finding
    alone **fails capture** — is catalog-onboarding conversion (§9.4A).

    Features Datum genuinely cannot model import with an `unsupported_source_feature`
    finding naming the feature, which is level (a) only. **The group-bearing population is
    accounted for by condition 27D — all 44 group-bearing sources, with the 10
    panelization files reported separately as R33 refusals — not by the census's 12 first
    refusals.** The loss is then visible and re-importable rather than silent.
29. **[NATIVE]** **Padstack shape** (§4.12). A pad with an authored clearance round-trips and is
    distinguishable from an inherited one; an oval bore and an offset bore round-trip;
    a polygon land with a rect anchor, an authored stroke width and a through bore
    round-trips; and an **authored** unnamed copper land — created in Datum, not
    imported — **survives a reopen of the footprint with its copper intact and creates no
    `PackageTerminal`.** *That an unnamed land arrives from a KiCad `custom` pad is
    conversion and is downstream (§9.4A).*

    **Pad corner chamfer — two specimens, because ratio and corner are independent
    (§4.12e):**
    - a **ratio-only** pad — `chamfer_ratio` stores and round-trips with an **empty corner
      set**, and no corner is chamfered;
    - a **rotated** pad with an explicit corner selection — the chamfer appears on the
      selected corner **in the pad's own frame**, verified **on its physical layer** after
      placement. **Negative control:** a resolver applying the corner in board space
      chamfers the wrong corner on a rotated pad, which is geometrically valid, visually
      plausible, and wrong.
30. **[NATIVE]** **The DRC sequence is observable, and the outline is never touched** (§3.11, §4.13).
    **REPLACES an earlier condition that required a footprint's cut-out to appear in the
    resolved board outline and fabrication output** — which an implementer following it
    would have had to satisfy by violating the owner's design rule, and which contradicted
    condition 39 in committed text (§12.31).

    What is graded instead is the **warning lifecycle**, in three steps on one board:

    | step | expected |
    |---|---|
    | place the edge connector **across** the board edge | a DRC warning is **raised and visible** |
    | **move it clear** of the edge | the **same warning clears** |
    | **remove it** | the outline **and** the fabrication profile **still match the starting board**, byte for byte |

    - **The warning must clear on its own**, not on a rebuild or a reopen: a violation
      that persists after the cause is removed is as wrong as one that never appears.
    - **A warning is not an error.** Owner-directed: *"sometimes designs require that
      compoents footprint must violate the edge DRC"*, so the design remains valid and
      the board remains fabricable with the violation outstanding and knowingly accepted.
    - **The starting board is the reference for step three**, so this condition also
      detects a merge that is applied and then imperfectly reverted — which a
      place-then-inspect test would pass.
31. **Courtyard state is correct per asset — four states, and a waiver is not a
    defect** (§3.4, H-12). Every imported footprint carries one of `waived`,
    `inherited`, `derived_verified` or `unresolved`, and the grading is per state, not
    a single count:

    **31N — [NATIVE].** **Author one asset in each of the four states** and confirm each
    is stored, queryable and distinguishable at every surface — in particular that
    `waived` and `unresolved` do **not** render or report identically, and that an
    authored `waived` asset **never acquires a fabricated courtyard**.

    **31D — [DOWNSTREAM].** That the **205** measured source files declaring
    `allow_missing_courtyard` import as **`waived`** with **zero** of them carrying a
    fabricated courtyard is catalog-onboarding conversion (§9.4A).

    The remaining per-state requirements apply to both identifiers:
    - A footprint with source courtyard artwork and no verified body dimension imports
      as **`inherited`**, with the contour preserved — including the measured arc
      shapes (218 files carry a courtyard-layer arc; the dominant unsupported form is
      one arc plus three straight edges, 80 files).
    - **`derived_verified` requires both inputs verified.** An inferred body dimension
      with an unverified density class yields `unresolved`, never
      `derived_verified` — two unverified inputs do not make a verified clearance.
    - **`unresolved` is reported to the designer and to DRC as unknown**, and is
      distinguishable from `waived` at every surface. Negative control: a `waived` and
      an `unresolved` asset must not render or report identically.

    **What the earlier wording got wrong, kept here so it does not return:** *"every
    imported footprint has a courtyard"* would have forced a fabricated clearance onto
    205 assets whose authors explicitly declared none applies.

32. **Shared drawing preserves electrical identity (R11, §3.2) — two identifiers.**

    **32N — [NATIVE].** Required case: two
    Parts bound to **one shared symbol drawing** whose pin numbering differs — the
    verified pair is **2N7000** (pin 1 = S, pin 3 = D) and **BS107** (pin 1 = D,
    pin 3 = S) from `Transistor_FET.kicad_sym`. Place both from the schematic and carry
    both to a board. **Each Part's pin numbering, pin electrical roles and pin→pad map
    arrive unchanged**, so the net attached to the source of one is attached to the
    source of the other — not to its drain.

    **Negative control, and it is the point of the case:** an implementation that
    collapses a signature group to one asset and shares the pin mapping with the drawing
    passes every geometric check and **fails this condition.** **Two authored Parts on one
    authored drawing are sufficient** — no corpus is required to demonstrate that a shared
    drawing must not carry numbering.

    **32D — [DOWNSTREAM].** The standing regression over the measured **434 signature
    groups / 4,260 symbols** differing in pin assignment or anchor tuple — *no group
    collapsed without a per-member electrical comparison* — is a **catalog-onboarding**
    obligation (§9.4A), since it grades a corpus-wide decision rather than a native
    capability.

33. **[NATIVE]** **An incomplete mechanical export FAILS rather than completing** (§3.6, R29). A
    vocabulary test is not sufficient, because the **escalation** is keyed on a KiCad
    layer **name** and R29 removes those names. This condition grades **exit code and
    whether an output file is written — not whether a message exists**, because a message
    already exists unconditionally at load (§3.6).

    **Fixture:** a footprint whose **courtyard or fabrication** artwork includes an arc
    outside exact arithmetic range — the same class as the census's 102 `ArithmeticRange`
    cases, and it must carry width > 0, a non-nil uuid and non-collinear anchors or
    `range_finding()` returns `None` — placed on a board whose stackup carries that
    mechanical layer under **Datum's own layer-function name**, not `F.Fab` / `F.CrtYd`.
    Exported through **`mechanical.rs:326` via the single-layer CLI command**
    (`layer_commands.rs:73`), which passes `Some(layer)` and no preflight.

    **`layers.rs:630` must NOT be the graded path.** It passes `selected_layer = None`,
    which makes the filter unreachable, so it reports correctly under Datum-named layers
    and would read as a pass against a path that cannot exhibit the defect. It belongs in
    the controls, not the test.

    - **The export fails and writes no output file.** The arc's geometry cannot be
      represented, so the export must refuse rather than emit a gerber that silently
      lacks it. Passing requires that the escalation survive the stackup layer being
      named in Datum's vocabulary — i.e. it is keyed on **layer function**, not on
      `l.name.eq_ignore_ascii_case(finding.role)`.
    - **Observables, captured separately:** exit code, whether `out` exists afterwards,
      the written gerber's flash/aperture count, and **stdout and stderr captured apart
      from each other** — the whole finding turns on a message going to stderr while the
      command returns success, so lumping the streams measures the wrong thing.
    - **Negative control, and it is the point of the case:** run the same fixture on
      today's code. The finding is `continue`d away at `artwork.rs:26-33` because the name
      comparison fails, `:50` never bails, and **the gerber is written with a zero exit
      code while a stderr line from load reports the finding.** The defect to observe is
      the **successful completion**, not an absence of output.
    - **Status: PREDICTED from the code, NOT measured — and deliberately so.** The
      measurement is deferred rather than dropped, and the complete fixture specification
      lives in tracker row `dat-layer-identity-remap-qha1` (comment dated 2026-11-25)
      together with the sibling row `dat-layer-identity-remap-qha1.3`, so any session can
      execute it without this conversation. It needs a native project with two stackups
      differing only in one layer's name and a guarded `datum-eda` build. **Everything
      this condition asserts is enumeration, independently verified in two sessions**
      (§3.6, §12.9–§12.12); the run would confirm predicted behaviour rather than
      establish the finding. The word "predicted" is replaced only by observed stdout,
      stderr, exit code and flash count. **Status: predicted from the code, NOT yet measured** — the
      measurement needs a native project fixture and a guarded build, and is in progress
      (`qha1.3`). The word "predicted" is replaced only by an observed run.
    - **Counter-case, so the condition does not over-reach:** a **silkscreen** export
      must **not** be required to report mechanical withholding. `unassigned_mechanical`
      never holds silkscreen layers and `ArtworkRangeFinding` has no silkscreen role, so
      a report there would concern geometry irrelevant to the run. Verified caller map:
      the only `require_fabrication = false` caller is `artwork.rs:60` inside
      `silkscreen_artwork`.
    - **Second counter-case, which is also the severity control:** the `None`-selector
      preflight path (`layers.rs:630`) **must** report and bail under Datum-named layers.
      That proves the name comparison is the discriminator rather than something else,
      and it bounds the exposure — set-export flows are protected by preflight
      (`set_export.rs:15`, `manufacturing/scope.rs:51`) while the single-layer command
      (`layer_commands.rs:73`) is not.
    - **`unassigned_mechanical` is already adequately surfaced** (§3.6) and is not what
      this condition grades; the GUI notice at `native_board_graphics.rs:111` is the
      behaviour the mechanical paths already match.

34. **Adhesive data is preserved in all three classes — nothing is deleted** (§3.5,
    R30/R31/R32). The vocabulary goes; the data does not.

    **34N — [NATIVE].** **Author** an adhesive deposit as `process_definition` data —
    `{ uuid, face, center, diameter_nm }` with `diameter_nm` the **painted** extent
    (§3.5) — plus a footprint carrying a body-feature contour and a keepout with a mixed
    layer span. All three store, round-trip and are queryable, and **no adhesive layer
    appears in the native vocabulary.**

    **34D — [DOWNSTREAM].** Everything below is **conversion of the measured corpus split
    (56 / 25 / 1, zero exceptions by producer)** and belongs to catalog onboarding
    (§9.4A). Graded per class:

    - **56 filled glue dots → typed deposits, with the PHYSICAL extent verified.** Each
      imports as `{ uuid, face, center, diameter_nm }`, carried as `process_definition`
      data and **not** as a drawing layer.

      **Required specimen and value:**
      `Crystal.pretty/Crystal_SMD_5032-2Pin_5.0x3.2mm.kicad_mod` — radius 0.40 mm,
      stroke 0.10 mm, filled — must import as **`diameter_nm = 900000`**, the painted
      extent (§3.5). **Negative control: `800000` fails.** That is the value a
      twice-the-radius implementation produces, it is wrong by 11% of the deposit, and no
      geometric or schema check distinguishes it from the correct one — only this value
      does.
      Negative control 2: an implementation that **deletes** the geometry — which an
      earlier draft of this specification instructed — fails, because R32's record is then
      empty.
    - **25 unfilled outline-ring files → artwork preserved for relayering.** The contours
      survive with their stroke widths, are **absent from any adhesive/glue process
      output**, and each asset carries a `legacy_process` triage finding for rework
      (§4.11). Specimen class detail: a ring whose stroke exceeds its own radius is not a
      dispensable deposit, so admitting it as one is a failure.
    - **1 rule-area file → ALL FIVE restrictions and the layer span preserved, per
      polygon.** The sensor specimen in condition 18. Measured: each of its four zones
      carries `(keepout (tracks not_allowed) (vias not_allowed) (pads not_allowed)
      (copperpour not_allowed) (footprints not_allowed))` — **five prohibitions × four
      polygons = 20 explicit restrictions.**

      **A track-only check verifies 4 and misses 16.** Passing requires all five
      restriction kinds to survive on each of the four polygons, together with the
      `"F.Cu" "F.Adhes" "F.Paste"` span. **Silently dropping `F.Adhes` from the span
      fails, and so does importing the polygons as track-keepouts only** — which is what
      a v1-shaped `CopperPourKeepout` would produce, since it carries one restriction
      kind (§3.4).
    - **Across all 82:** zero native assets retain an adhesive *layer* in their
      vocabulary, and zero source adhesive nodes are lost without either a native
      representation or a recorded finding naming them.

35. **Panelization is outside the native asset model — two identifiers, and the native
    one is the load-bearing half** (§3.11, R33).

    **35N — [NATIVE], and the refusal keys on DECLARED INTENT rather than on geometry.**

    **The ambiguity this resolves:** a mouse-bite break tab and a legitimate hole-only
    mounting footprint can be **geometrically indistinguishable** — both are non-plated
    holes in a row — and **R26 requires the second to be accepted** (§3.3). A refusal keyed
    on hole patterns would reject lawful mounting hardware.

    **So what is refused is the DESIGNER'S EXPLICIT REQUEST for panel scope**: authoring an
    asset that **declares a panel-scoped feature kind** — a break tab, a mouse-bite, a
    v-score line — i.e. a feature whose declared purpose is **separating one board from
    another**. That declaration is what R33 places outside the library's asset model, and
    it is a **named intent the designer supplies**, not a shape the library infers.

    **Three assertions, and the second is what makes the first meaningful:**
    1. **Authoring an asset with a declared panel-scoped feature kind is REFUSED**, with a
       reason naming the absent panel scope.
    2. **An ordinary hole-only mounting footprint with a similar hole pattern is
       ACCEPTED** — R26's asset class is untouched, and an implementation that refuses it
       **fails**, having implemented a geometry filter rather than a scope boundary.
    3. **Query active library assets after the refusal: the refused asset is absent.** A
       refusal that reports an error and still stores the asset has not refused it.

    **Separately, and not as part of the refusal test:** a board **already pinned** to a
    retired panelization revision **still reopens and resolves it** (§9.3 condition 16N).
    R33 removes the class from the authoring surface, not from a design that already used
    it. *These are two different checks and must not be collapsed: the first is about what
    the library accepts, the second about what an existing design keeps.*

    **DBV2 designs no panel tooling.** It states only that a declared panel feature is not
    a library asset; where such a feature does live is a roadmap question (§3.11 item 5).

    > **Why this is required and why condition 39 does not cover it.** A library could
    > **admit** a mouse-bite panel feature as an ordinary footprint, leave the authored
    > board outline untouched, and **pass condition 39** — because 39 grades only that the
    > outline is unchanged. The asset would then exist in the native model, which is
    > exactly what R33 forbids. **Condition 39 tests the outline; 35N tests the asset
    > model.**

    **A board already pinned to a retired panelization revision still resolves it**
    (§9.3 condition 16N) — R33 removes the class from the library's authoring surface, not
    from a design that already used it.

    **35D — [DOWNSTREAM].** The **31** `Panelization.pretty` source files — 9
    `BreakLine_*`, 22 `MouseBite-*` — import as **refusals carrying a recorded reason that
    names the absent panel scope**, not as footprints and not as silent drops (§4.11), and
    the disposition of the **two installed baseline jumpers** is named (§9.1).

    - **Negative control shared by both identifiers:** an implementation that admits a
      declared panel feature as a footprint **fails** — in 35N when authored, in 35D when
      imported — because that is the modelling error R33 exists to refuse, and the corpus
      exhibits it while the corpus is not authority (§11, rule 8).

36. **A designer finds a part by what it IS, not by its filename** (§3.9, R1) — **two
    identifiers.**

    **36N — [NATIVE].** The search vocabulary is carried, not overwritten, on authored
    records.

    - **Graded on AUTHORED FIXTURES, with zero imported assets.** Author a footprint
      directly in the store with a description and a non-empty tag set; it round-trips,
      both fields are queryable, and both survive a projection rebuild (condition 15).
      *The corpus figures — `descr` on 15,415 of 15,416 and `tags` on 15,279 — are
      **sufficiency evidence that these fields are worth having**, and are graded in the
      import stage, not here.*
    - **Negative control, and it is the one that matters:** `tags` must not contain
      `source-format:kicad` as its only member. That is what `convert.rs:70` writes
      today, and because the field is **occupied** rather than empty, a check that merely
      asserts "tags are present" **passes on the defect**. The test asserts source tokens
      are present — e.g. a `PCIe` card-edge footprint carries `PCIe`.
    - **Free-text search has a NAMED result that must appear and a NAMED result that must
      be excluded.** The earlier wording — *"a search for `connector THT 2 row 2.54 pitch
      header` returns the matching footprints"* — **specified a query that returns
      nothing**, and that is measured, not suspected:

      | search surface | sources matching all seven terms |
      |---|---:|
      | name + `descr` + `tags` | **0 of 15,416** |
      | the same, **plus the library-family name** | **326** |

      The seven terms are all real corpus tokens, but no single asset carries all of them
      in its own fields: `connector` lives in the **library-family directory**
      (`Connector_IDC`, `Connector_PinHeader`, …), not in the footprint's name,
      description or tags.

      **So this condition first requires a decision DBV2 must state, and §4.3 states it:
      whether the library-family name participates in search, and how terms match.** DBV2
      specifies **yes** — `library_family` is a searchable field on `footprint_meta` — and
      **term matching is case-insensitive substring over the union of `library_family`,
      `name`, `description` and `tags`, with all terms required (AND, not OR).** Without
      the family field the measured answer to the designer's most natural query is zero
      results.

      **Must appear:** `Connector_IDC/IDC-Header_2x08-1MP_P2.54mm_Latch_Vertical` — a
      2-row 2.54 mm through-hole header, one of the 326.
      **Must be excluded:** `Connector_PinHeader_1.27mm/PinHeader_2x08_P1.27mm_Vertical` —
      same connector family, same 2 rows, same 8 positions per row, **different pitch**, so
      the `2.54` term must exclude it. A matcher that drops unmatched terms, or ORs them,
      returns this and fails.

      **Both are AUTHORED as fixtures for 36N** — two records carrying those
      `library_family`, `name`, `description` and `tags` values, written directly into an
      empty store. The corpus is where the pair was *found*; it is not where the test gets
      them.

    **36D — [DOWNSTREAM].** **Re-run the same query against the IMPORTED catalog** and
    expect the same two outcomes — `IDC-Header_2x08-1MP_P2.54mm_Latch_Vertical` present,
    `PinHeader_2x08_P1.27mm_Vertical` absent — plus the corpus-wide field coverage
    (`descr` on 15,415 of 15,416, `tags` on 15,279) over **admitted** assets whose sources
    declare the field. **36N proves the index works; 36D proves the conversion filled
    it.**

      **That gives the designer workflow, the index design and §9.3's performance test the
      same observable behavior**, which none of them had while the query returned nothing.
    - **A provenance marker belongs in provenance, not in `tags`** — a native schema rule,
      graded on an authored record: a marker written to the asset's provenance is readable
      there and **absent from `tags`**, so `tags` carries only authored vocabulary.

      *The specific `source-format:kicad` marker, and the proof that moving it out of
      `tags` loses nothing on imported assets, is **catalog-onboarding** work. A
      `source-format:kicad` fixture has no place in a test that must pass on an empty store
      with zero imports (§12.32).*
    - **`datasheet` is unwritable without a basis.** Negative control: an attempt to
      write a `datasheet` value with no `datasheet_basis` is **refused by the schema**,
      and a value whose basis is `derived` does not satisfy R17's authored-or-corroborated
      requirement (§4.6). **This grades the invariant, not where any particular value came
      from** — a sourcing rule would be import-unit work (§12.24).

37. **[NATIVE]** **A shared drawing cannot carry pin numbering** (§3.1, §3.2, R11). The required
    structural check, and it is the one an implementation built on today's types fails
    while satisfying every other condition:

    - **The pin number is a field of the Unit's `Pin`, not of `SymbolPinAnchor`.** Grep
      the native model: `Pin` carries a number and no symbol-side anchor does. Today the
      reverse is true (`pool/pin.rs:7` has none; `pool/symbol.rs:79` has it).
    - **Pin identity is not derived from the pin number.** Negative control: two Units
      that differ only in numbering produce pins whose **identities are unrelated to the
      numbers**, so a renumbering is not a new Unit. Today `pins.rs:53` interpolates the
      number into the pin UUID.
    - **Condition 32's 2N7000/BS107 pair passes through a shared drawing** — which it
      cannot if the number lives on the drawing. Conditions 32 and 37 are the same
      requirement checked from the data side and the type side; **an implementation can
      pass 32 by not sharing and still fail 37.**
    - **The RESOLVED pin-to-pad mapping is demonstrated for both Parts** (§3.1). One
      drawing, **one Unit**, two Part↔Unit bindings: 2N7000 resolves pin 1 → S and pin 3 →
      D, BS107 resolves pin 1 → D and pin 3 → S, **and both are placed and carried to a
      board where the pad each net lands on is checked.** The test reads the *resolved*
      value, not the stored one on either object — an implementation that stores correctly
      and resolves in the wrong precedence order passes an inspection and fails a board.
    - **Negative control on the precedence:** a Part with **no** binding override resolves
      to the Unit default, and a binding overriding **one** pin leaves the others at their
      defaults. A resolver treating a partial binding as a complete replacement silently
      renumbers the pins it was not told about.

38. **The symbol and unit axes carry what the source models** (§3.9) — **two
    identifiers.**

    **38N — [NATIVE].** Graded on authored fixtures, with two constants as negative
    controls:

    - **`swap_group` is not 0 on every row — proven on an EXPLICITLY AUTHORED nonzero
      group.** Author a unit with two pins in swap group **1** and one pin in group **0**;
      the stored unit reports `swap_group_count` 1, the two grouped pins report group 1,
      and the ungrouped pin reports 0. `pins.rs:81` hardcodes 0 today, so a check asserting
      the column exists passes on the defect.

      **The group is authored, never inferred.** Passing must not require deciding which
      pins are electrically interchangeable — that is a judgement the test has no basis to
      make and a library must not guess (§3.2's 2N7000/BS107 lesson). The fixture states
      the grouping; the test checks it survived.
    - **`decoration` is not `None` on every row.** Author one pin of each decoration
      Datum supports — at minimum `inverted` and `clock` — and each **renders with its
      mark**; an inverted pin without its bar reads as the opposite of the circuit.
      *Sufficiency evidence, graded in the import stage: 1,842 non-line pin graphics
      across 56 source libraries — inverted 1,194, clock 516, input_low 61, output_low 38,
      inverted_clock 28, clock_low 3, non_logic 2.*
    - **An authored alternate pin function round-trips.** Author a pin carrying one
      alternate; it stores, is queryable through `has_alternate_functions`, and survives a
      rebuild. *Import-stage grading, separately: alternates either import or refuse with a
      recorded finding naming them — **876,081 declarations across 47 of 223 source
      libraries** — and `alternates: Vec::new()` beside a populated native field with no
      finding fails.*
    - **Every electrical type Datum supports round-trips on an authored pin**, one pin per
      type. *Import-stage grading: the two unmapped source types, `unspecified` 33 and
      `free` 25 across 13 libraries, import or refuse by name.*
    - **`description`, `keywords`, `datasheet`, `footprint_filters` and
      `source_footprint_ref` are queryable on `symbol_meta`** — authored directly, each
      with a non-empty value, each reachable by search after a reopen. This grades
      **reachability**, which is the native capability.

    **38D — [DOWNSTREAM].** **Symbol and pin fidelity on ADMITTED symbols**: keywords,
    datasheet, footprint binding, swap groups, decorations and alternates are carried from
    each admitted source that declares them, with the denominator stated per field
    (non-empty on 98.5%, 98.4%, 96.6%, 95.0% and 79.2% of 22,583 source symbols), and the
    876,081 alternate declarations and 1,842 non-line pin graphics either imported or
    refused with a finding naming them.

      *Sufficiency evidence for the columns' existence, and import-stage grading uses it:
      non-empty on 98.5%, 98.4%, 96.6%, 95.0% and **79.2%** of 22,583 source symbols. All
      five properties are **present** at or near 100%, so a presence-graded condition would
      be satisfied by 766 empty datasheets and 4,706 empty footprint bindings (§11).*

39. **[NATIVE]** **The authored board outline is the board's, and no footprint changes it** (§3.11,
    §4.13). Owner-directed: *"a footprint should never modify a board outline. edge
    violations sould be set by DRC and trigger warnings."*

    - **Place, move and remove an edge connector** — one of the 92 card-edge footprints —
      and the **authored board outline is byte-identical before and after each operation**,
      as is the **fabrication profile** emitted from it. Three operations, not one: a merge
      that happens on placement may also happen on move.
    - **The DRC warning follows condition 30's LIFECYCLE, not a "visible throughout"
      rule.** An earlier wording required an applicable warning to remain visible across
      all three operations, which would demand a **stale warning after the connector is
      removed** — the opposite of condition 30's requirement that the warning clear when
      the cause does. The warning is raised while the connector crosses the edge, **clears
      when it is moved clear, and is absent after removal.**
    - The footprint's copper crossing the board edge is a **reportable violation a designer
      may knowingly accept** — not geometry the library imposes, and not an error that
      blocks the design.
    - **Negative control:** an implementation whose placement resolver merges
      footprint-contributed geometry into the outline **fails**, even if the resulting
      outline looks correct — the defect is that the library wrote to the board's
      authority, and a correct-looking result is the case most likely to pass a visual
      check.
    - **This condition does not decide what a footprint may carry.** The card-edge and
      cut-out cohorts stay reserved under §8 H-14; it grades only that the outline is not
      modified.

**Not accepted as evidence:** the design record §3I prototype figures as originally
stated. §5.2 supersedes them with a decomposed re-measurement, and §5.2's own
figures are a hypothesis for condition 9 to test on the candidate, not its result.

---

## 10. What this specification does not cover

- **Import.** No converter change is authorized or specified here. The eight refusal
  families and the +1,292 projection belong to the import unit, which follows this
  spec per §1.2. The 14,950 / 97.0% figure is a **projection**: the census records
  only the first error per file, so a file credited to one fix may refuse again on
  another. **DBV2-R28** — the rendering-study refinement guides — is a ratified
  **sequencing dependency on that unit**, not on this schema.
- **Publication of the pinned corpus.** The set is **enumerated, not subtracted**:
  corpus 15,416; accepted by the current converter 13,658; installed 3,144; installed
  **and** accepted 3,143; installed **not** accepted 1; **accepted not installed =
  10,515.** The deliverable target is **10,514**, one fewer, because one listed path is
  already installed from a scratch workspace with identical source bytes and the same
  native UUID. Both numbers are correct for what they count, and no installed head came
  from a converter vintage today's code rejects.

  Its done statement needs the minimum yield fixed in §9.1 — *"present or carries a
  recorded refusal"* can be satisfied at zero imports.

  **One claim this specification previously made is WITHDRAWN:** that the publication
  route *"cannot run as written"* because it hands a migrated SQLite store to an exporter
  expecting a project directory. Measured against the live catalog, the corrected route
  **has already run** — `workspace_transactions` holds an `import` transaction taking
  generation 2→3 whose request names a `.sqlite` candidate with a selection. The
  directory-expecting exporter is real but is **not on that route**. The defective step
  belonged to one *proposed* plan and is unnecessary.

  **The route's mechanics, host configuration and remaining work are NOT specified
  here** — they are the publication unit's, and an earlier revision carried 63 lines of
  CLI invocations, `file:line` call paths, an environment-variable prescription and a
  named one-line code change inside this very section, which opens *"no converter change
  is authorized or specified here."* A scope exclusion that contains an implementation
  plan is not an exclusion. Those findings are verified and retained **in the design
  record and tracker row `dat-layer-identity-remap-qha1`'s sibling publication rows**,
  where they are actionable.

  **What bears on DBV2 and stays:** the corrected route reads a staged store **as a
  SQLite store** under schema 2, which DBV2 must therefore keep satisfiable (§7.2's
  `store_metadata` assessment); the **full-scale outcome is UNMEASURED** — no store
  holding the full 13,658 has ever been staged, the largest found on disk holds 9,108;
  and the route adds **footprints only**, so symbol publication is a separate question
  this specification does not answer.
- **The rework campaign.** Its specification and operating procedure are separate
  artifacts, fixed outside the campaign and frozen before it starts. **DBV2-R27** —
  one agent, serial — belongs there; it returns the moment anything parallel is
  proposed, and it still cannot be a textual merge of geometry. §8 H-4 blocks that
  specification, not this one.
- **Stage three's unassessed half.** §7.2 names it rather than leaving it implicit.

---

## 11. Verification method for this document's own figures

Every number here is from measurement or arithmetic over measurement, never from
reading code. Sources:

- Live store figures: `library.sqlite` generation 4, opened `mode=ro&immutable=1` or
  `PRAGMA query_only`, per-object bytes from `dbstat`.
- §5.2 query figures: re-measured 2026-11-25 on read-only copies of the 2026-11-22
  prototype stores, 20 warm iterations, median reported, `EXPLAIN QUERY PLAN`
  recorded for every row.
- Corpus figures: token and refusal censuses over the source library, read-only.
- Converter defect figures (§3.7): census counts, not samples.

**Eleven standing rules, stated as rules so they survive a context-cleared reader.** Every one was learned by being wrong in a way care alone would not have
caught, which is why each is stated as a **fact about a claim's scope** rather than as
advice. The design record's corrections log §6 is the full record; these are the rules
themselves:

- **A grep's `-r` path argument IS the claim's scope.** A search over
  `crates/engine/src/` cannot support a sentence beginning *"nothing in Datum…"*. To
  make a product-wide claim, search product-wide — `crates/` — and say which path was
  searched. The withdrawn `unassigned_mechanical` claim (§3.6) is the worked example.
- **A function's behaviour is not a product claim until the callers of EVERY function
  in the path — the loader included — are enumerated and their arguments read.** This is
  the concrete instrument behind the rule above, and it is what corrected the withholding
  defect four times (§12.9–§12.11). Reading `board_artwork` showed what its gate does;
  enumerating its five callers showed which are exposed (four of five, the `None` caller
  immune); enumerating *those* callers showed a designer reaches an exposed one with no
  preflight; and enumerating the callers of the **loader** — a function already read
  twice without ever asking who calls it — revealed an unconditional `eprintln!` three
  frames up that changed the defect from *silent loss* to *downgraded escalation*.
  **A gate three frames up changes the answer, and no amount of care at the gate itself
  reveals it.** Reasoning about a function predicts; enumerating the whole path measures.
  **The rule is not code-specific.** It governs structural claims about a *document*
  identically: "this section's organizing principle must have produced a coverage gap"
  is one frame, and "does the independent instrument exist, is it independent, does it
  cover what it should" is the next one outward — and that next frame changed the answer
  (§12.16). A claim about an artifact's shape needs the same enumeration as a claim about
  a function's behaviour.

  **The stopping condition is the honest part: keep going outward until the conclusion
  stops changing.** The four corrections landed at three *different* depths — one
  function's callers, the callers' callers, and the loader's callers — and nobody knew in
  advance how far out the answer lived. A claim is ready when one more frame outward
  changes nothing, not when the reader feels satisfied.
- **A figure carries its UNIT, its PREDICATE and its COHORT, because two correct counts
  diverge along three different axes and every divergence reads as a contradiction to a
  later reader.** Three instances in this effort, one per axis:

  | instance | the two figures | what varied |
  |---|---|---|
  | panelization | **31** files in the class / **20** carrying `Edge.Cuts` | **COHORT** — same unit, different population. R33 removes the class, so 31 is the governing figure (§3.11) |
  | card-edge chamfer | **70** matching `Chamfer <n> degree` / **72** mentioning chamfer in the two libraries | **PREDICATE** — same unit and cohort, and the 2-file difference was itself a finding, the setback datum (§4.13) |
  | the column schema | **~47** column assignments / **44** table rows | **UNIT** — several rows group columns sharing one basis (§4.3) |

  **None of the six figures is wrong and no pair is in conflict.** In each case two
  sessions carried different numbers for weeks with nothing stating which axis differed,
  and in one the divergence was mistaken for an error before it turned out to be a
  measurement. **The fix is one clause attached to the number, and it is cheaper than
  every reconciliation it prevents.**
- **A substring match's TOKEN BOUNDARY is part of the claim's scope.** `(zone` matched
  **1,352** files because it also matches `(zone_connect`, present in 1,138 — a pad's
  thermal-relief policy, not a rule area. The word-boundary count is **473 declarations
  in 228 files**, and 14 files carry both constructs. S-expression corpora are full of
  compound tokens whose prefixes are themselves valid tokens, so a prefix match over one
  is an upper bound until the boundary is stated (§3.4).
  **Four instances in this effort, four different matchers, every one under-reporting:**
  `(zone` against `(zone_connect` (1,352 vs 473); the census harness's `take(45)`; two
  nested-s-expression regexes that matched **nothing** and reported 0/0, which read as a
  clean result rather than a broken instrument (a balanced-paren walk returned 56/25/1,
  §3.5); and a filename regex for the card-edge cohort returning 82/830/53% against the
  correct 92/1,155/74%, where the right cut was by **library directory** (§4.13).

  **A cheaper detection than a second predicate, when the matcher returns CATEGORIES:
  ask whether the returned categories are category members at all.** Two sessions
  independently ran an unanchored `\(pin\s+(\w+)\s+(\w+)` over the symbol libraries and
  both got artifact rows — `number` 360 and `consists` 360 — in a list that was supposed
  to hold electrical pin types and pin graphic styles. **The counts were perfectly
  plausible; the tokens were not members of the category.** Excluding them gave 58 and
  1,842, matching between sessions exactly. So the detection was **semantic, not
  numeric** — which the numeric heuristic below does not predict and does not replace.

  **The detection heuristic, which is the useful part: a matcher's failure mode is a
  SMALLER PLAUSIBLE NUMBER, not an obvious one.** None of the four errored or returned an
  absurd value. So **a count that looks reasonable is not evidence the matcher worked** —
  the check is a known positive, or a second predicate whose difference you then explain.
  **A zero is a measurement only once the instrument has returned non-zero on a known
  positive.**
- **A CORPUS CAN ONLY TELL YOU WHAT ITS PRODUCER MODELLED. IT CANNOT TELL YOU THE
  MODEL IS WRONG.** Measuring 15,416 KiCad footprints with perfect rigour reproduces
  **KiCad's architecture**, because the corpus *is* KiCad's output. **So a measurement
  over a single tool's output cannot establish architecture.** Before adopting a shape
  the corpus exhibits, check it against at least one independent professional
  implementation and against the output standard.

  Two instances, and both corrections came from the owner's domain experience rather than
  from measurement: **layer identity** (§3.6 — the inherited vocabulary was measured
  accurately and was still the wrong vocabulary to carry) and **panelization** (§3.11 —
  the cohort was measured correctly, named correctly, and then proposed for promotion to
  a first-class asset class, which is KiCad's modelling error promoted to a requirement).
  In both the measurement was right and the inference carried the defect.

  **And the inverse holds equally: a corpus cannot tell you its model is RIGHT either.**
  In both directions you have to look outside it. Pad corner chamfering is typed, named
  and dimensioned in the source and **absent from Datum**, and two sessions missed it for
  the same reason they missed panelization — **both were asking which of the corpus's
  shapes to REJECT, never which to ADOPT.** Rule 8 is usually read as a guard against
  inheriting a bad model; it is equally a guard against overlooking a good one.

  **This is a real limit on cross-checking, and it is why both corrections came from
  outside it.** Two sessions re-running each other's claims against the code and the
  corpus cannot find an error **both inherited from a shared source** — and the corpus
  was the shared source. Every other rule here is about verifying a claim; this one is
  about the claim's whole basis.

  #### What mutual verification cannot do — recorded as a specification, not a complaint

  **Measured over this specification's own history: every finding that changed the
  ARCHITECTURE came from the owner, and every finding the two reviewing sessions produced
  was an error inside a frame he had already set or corrected.**

  | architecture-changing correction | source |
  |---|---|
  | layer identity is Datum's own, not KiCad's (§3.6, R29) | **owner** |
  | panelization is not a library asset class (§3.11, R33) | **owner** |
  | the datasheet thread is import work, not schema work (§12.24) | **owner** |
  | the column schema's derivation asked the wrong question (§4.3, §12.25) | **owner** |
  | four wrong statements of the withheld-geometry defect; a false retraction; three contamination instances; six unhomed requirements; the misplaced pin number | **the two sessions** |

  **The second row is not a lesser contribution — it is a different kind.** Those were
  real defects and several were severe. But all of them were **errors inside a frame**,
  and the frame was corrected four times from outside the pair while the pair was
  verifying each other's work.

  **So the honest specification of mutual verification is: it catches errors inside a
  shared frame and cannot catch the frame, because both readers inherit it.** Rule 8 is
  the only rule here that points at the frame, and **satisfying it requires a source
  outside the corpus and outside both readers** — which for H-1, H-4 and H-12 this project
  does not have, and those three holes say so (*"cannot be checked from here"*).

  **A future reader should expect this and not rediscover it.** A third reviewer added to
  the same frame will find more errors of the same kind and will still not find the frame.
  The thing to ask for instead is an **outside source** — a second professional
  implementation, a standards text, or the owner's domain experience — and to ask for it
  **by name**, since the three holes above are the ones where the project cannot supply
  it and silence there reads as coverage.
- **A measurement needs an AUTHORITY as well as a method: before recording a figure,
  name which document owns the decision it serves.** None of the other nine rules catches
  a **correct figure in the wrong artifact**, and that is now the most frequent defect in
  this specification's history — three instances, each a true measurement attached to the
  wrong authority, and **each remedy made the document smaller**: §10's publication
  mechanics (63 lines of migration tooling inside a scope exclusion, §12.16), §9.1's
  shortfall arithmetic (a campaign status inside an acceptance bar, §12.17), and the
  datasheet-URL thread (a sourcing rule inside a schema document, §12.24).

  **The test is one question — *which document owns the decision this figure serves?* —
  and it is cheaper than every remedy it prevents.**
- **A field being PRESENT is not a field having CONTENT, and they are different
  measurements.** Three instances in this effort: `standards_basis` and
  `style_profile_assertions` **structurally empty** across all 97,567 assets (§3.9);
  `tags` **occupied by a hardcoded constant**, which is why a presence check passes on the
  defect (§3.9, §9.5 cond. 36); and `Datasheet` **present on 100% of 22,583 source symbols
  and non-empty on 96.6%** (§8 H-5). **A requirement that needs content takes the
  non-empty count**, and a coverage figure states which of the two it is.
- **A measurement can be CORRECT and still not be ABOUT the claim it is offered
  against.** Checking what a figure is a measurement *of* is a separate step from
  checking the figure. The worked example is in §4.13: a corpus grep for `EdgeBevel`
  returned 0 and was offered as refuting a relayed figure — but `EdgeBevel` had been
  proposed as a **Datum type name**, while the corpus token reported throughout was
  `Chamfer`. The grep was accurate, the aim was wrong, and the resulting "correction"
  corrected nothing. **Before offering a measurement against a claim, restate the claim
  and check the measurement's subject matches it.**
- **A claim about ANY ARTIFACT'S CURRENT CONTENT is a state claim** — the working tree,
  a peer's file, or **one's own document** — and it carries its command and its output, or
  it is labelled unverified. **And this holds in a MESSAGE exactly as in a document.**

  **Twice in this effort, and the second instance crossed a session boundary.** The first
  was a `git status --porcelain specs/` read as a tree-wide conclusion (below). The second
  was *"§3 no longer says incomplete by a known method"* — sent to a peer session while
  the stale passage was still present in two places, from the session that had written
  both the stale text and the sweeps that superseded it. *"I know what my own document
  says"* is precisely the confidence that produces it.

  **The complement, and it is now a three-instance pattern: a claim about an artifact's
  SIZE, SHAPE or BACKLOG is a measurement, not an estimate.** The rule above covers an
  artifact's *content*; this covers *how much of it there is*. Three instances across two
  sessions, every one on the same boundary:

  | the instrumented half | the estimated half |
  |---|---|
  | four converter-axis sweeps, every claim re-run | a document-state claim, propagated between sessions unmeasured |
  | the entire ~47-column basis audit, derived twice independently | *"a substantial chunk"* of 31 columns needing a reference — **measured: 4 of 44 rows** |
  | the symbol-property sweep, measured over 22,583 symbols | a working-tree state claim read from a path-scoped `git status` |

  **Why this boundary survives eleven rules that would each have caught it elsewhere:
  claims about the documents themselves feel like CONTEXT rather than findings.** They
  arrive as the setup for the real work, so **they inherit the credibility of the work
  they introduce** — in one instance one session's prose carried the other's; in another
  a session's own sizing carried its own audit.

  **The sizing is often the load-bearing part.** *"Cheaper than a workflow review"* was
  the whole argument for a proposed split, and the figure under it was an assumption while
  every corpus and converter claim in the same hours was instrumented.

  **The clause that costs the most: a peer's state claim is not a measurement just
  because the message around it contains several.** The receiving session recorded that
  sentence into its own design record as fact, having independently re-run every code and
  corpus claim in the same message. **A housekeeping sentence arriving attached to four
  carefully measured findings reads as though it were the fifth.** The diagnosis both
  sessions converged on: **the measurements get the instrument and the surrounding prose
  gets an assumption.**
  The worked example is this session's: a `git status --porcelain specs/` returned one
  line, the absence of other entries was read as those files having become clean, and a
  working-tree-wide conclusion was sent to a peer session — *"the other lanes' files were
  swept, `docs/standards/` appears to have closed."* Measured unscoped, nothing had been
  swept and the gap was still open. That is the first rule above with `git status`
  substituted for `grep`.

  **Why it needs its own entry rather than being filed under rule one.** Every other
  misfire recorded here lived in an artifact or a code claim, where review eventually
  caught it. This one lived in an inter-session message, **the channel with no gate on
  it** — a peer had no reason to re-run a housekeeping statement from the session holding
  the file, and the hedge *"say so and I will verify rather than assume"* arrived in the
  same breath as the unverified claim. **A caveat written reflexively is not a practice.**
  The shape to refuse is an "appears to have" about a gate another party is relying on.

- **When a decision SUPERSEDES another, grep the artifact for the superseded
  instruction rather than trusting that it was updated.** The only rule here that is not
  about measurement, and the one that cost the most. A superseded instruction left
  standing is **worse than a wrong claim**: a claim misleads a reader, an instruction
  **gets executed.** Two instances, both destructive, both caught by the owner rather
  than by review:
  - §3.4's courtyard requirement, which taken alone would have written a fabricated
    clearance over **205** assets whose authors declared none applies (§12.6);
  - §3.5's *"delete the geometry"* for the **56** genuine glue dots, written before
    DBV2-R31/R32 existed and never revisited once they superseded it — it instructed the
    importer to destroy exactly what R32 specifies a home for (§12.13, §12.14).

  **Why review did not catch either.** Two sessions cross-checked every code claim in
  this specification and corrected four of them. Both stale instructions survived that,
  because cross-checking compares **text against code**, and neither defect is visible in
  the code — each text was internally coherent and the codebase had nothing to
  contradict. The defect is text against **a later decision**, and nothing in the method
  pointed there.
- **A similarity measurement yields CANDIDATES; only a comparison over the field that
  carries the MEANING yields equivalence.** Two instances of this error class are on
  record: *"~20 shared padstacks"* (geometry signature, withdrawn to 771 candidates,
  §5.3) and *"11,818 redundant symbols"* (drawing signature, corrected to a candidate
  pool, §3.2). Both compared a proxy and reported an identity.
- **A measurement harness's output limit is part of the claim's scope, exactly like a
  grep path.** `take(n)`, `head`, `LIMIT` and a truncated table all bound what the
  measurement can support. The census's `take(45)`
  (`corpus_census_harness.rs:50`) is why this specification refuses to call 15,416
  unreachable (§9.1 condition 2) — four causes are unprinted, therefore unexamined,
  therefore not evidence of a ceiling.

Claims this document does **not** make: any ratio between the 13,658-footprint
prototype and the 3,144-footprint v1 store, since those corpora differ by 4.3×; any
space saving from the split prototype, since it omits two tables (§5.3); any
unmeasured cold-cache figure; any Rust-path cost (§5.2); any net size saving before
a replacement index is sized (§5.1).

### 11.1 Claims withdrawn during the design work — NOT to be reintroduced

The design record keeps a corrections log of 33 withdrawn claims so they do not
return. These are the ones that bear on this specification's own text, recorded here
because a specification is exactly where a withdrawn claim creeps back in. **Revision
2 found one already reintroduced — the last row — and corrected it.**

| withdrawn | the correction that stands |
|---|---|
| "~20 shared padstacks" | **771 sharing CANDIDATES.** ~20 would require moving dimensions onto the pad reference — a real mechanism change, not a dedup |
| "88% garbage" | 88% is **overhead**; the reclaimable share is unknown while 446 MB of it is a functional index that must be replaced (§5.1) |
| "journaling records nobody edits is the largest cause of v1's size" | **wrong by 7×.** The journal is 3.9%; the index is 29%. DBV2-R4 re-grounded on lifecycle (§4.8) |
| "1,552 MB → 80.3 MB as the v2 saving" | **not like-for-like** — different contents in both directions. Only 188.0→104.2 and 104.2→80.3 are like-for-like shape measurements |
| "50× to 170× faster on a 4.3× larger dataset" | a blended range over seven rows, four with no comparator. Restated per query with both corpus sizes (§5.2) |
| "327,508 pads reduce to 3,665 distinct padstacks" as a sharing rate | the prototype's **stored** count after byte-level dedup (§5.2) |
| "118 MB confirms the earlier 123 MB projection" | 118 MB is **itself a projection** whose symbol/unit component was never built. Two projections on one unbuilt component cannot confirm each other |
| "the query timings carry to Rust unchanged" / "Rust will beat it" | **both struck as inference.** The Rust path is unmeasured (§5.2) |
| "DBV2-R2 budgets await owner ratification" | **wrong in both directions.** A budget's authority is its derivation; the owner neither supplies nor ratifies a measured number (§8 H-6) |
| "an asset's version is its git object identity" | withdrawn — it made git **mandatory**. Corrected to the content hash (§4.7) |
| "the schema is the healthy part" | too generous: parametric padstacks, per-field part inheritance and parametric selection are **absent**, not merely unpopulated |
| "delete retained source for refused footprints" | not obviously garbage — it is the seed for converting them later without re-reading the installation (§6.1) |
| "publish first, fix storage later" | **withdrawn twice.** Storage shape precedes publication or the padstack migration quadruples (§1.2) |
| "that is DBV2-R17's rule, arrived at independently by IPC" | overstated — IPC cautions against inferring item type from a refdes. An **analogy**, not independent arrival (§4.6) |
| **"purchasing identity does not exist in the corpus" / "there is nothing to import"** | **OVERSTATED.** What was measured is field population; part-like **names** are a second, unmeasured channel retained as candidates (§4.6). **Revision 1 reintroduced this; revision 2 corrected it** |

---

## 12. Revision history

> **How to read this section.** Each entry describes the document **as of its own
> revision** and is retained unedited, because a withdrawal must state what it withdrew.
> **Entries therefore contain present-tense sentences that were true when written and are
> not statements about the current document** — including claims about this
> specification's own completeness. Where an entry and the operative sections disagree,
> **the operative section governs**; §§1–11 are the specification and §12 is its history.

### Revision 1 — the three corrected defects (§12.1–§12.3)

Recorded rather than silently fixed, because the first invalidated this document's
strongest claim.

#### 12.1 The 228× did not support DBV2-R15

Revision 0's §3 made the metadata/geometry table split *"the one structural
requirement"* on a 95.59 ms → 0.42 ms comparison, and stated the prototype stores
were no longer on disk.

**Both stores exist.** Re-measured, the comparison changed three things at once: the
table split, a composite covering index, and the removal of two tables. The same
single table with the geometry blob still in it runs the query in **0.437 ms** once
it has the composite index. **The speedup was the index.** The split is worth
**16.7×** on row-fetching queries and **1.17×** on a metadata scan.

Revision 0 also reported a file-size reduction without noting that **97.68%** of it
is two tables the split prototype does not contain.

Three changes in revision 1: §5.2 carries the decomposition; §4.4 makes index shape
part of the schema; and the one-table/split choice moves to stage three (§7.1) as an
assessed verdict rather than a structural requirement.

**The general failure:** a conclusion was taken as measured when the measurement had
three independent variables in it. §11 now states what this document will not claim.

#### 12.2 Acceptance could be satisfied while missing the contents

Revision 0 had six numeric acceptance conditions and did not exercise a single
designer workflow. A Part carried a `has_simulation_model` flag where the contents
stage specified model type, model source, **ordered** pin-to-node bindings,
parameters, corner variants, an enable flag and model provenance. BOM and purchasing
had columns and no check.

Revision 1 specifies the simulation data at §3.6 and the purchasing/BOM behavior at
§4.6, and §9.1–§9.2 make them acceptance conditions with negative controls.
**Seventeen of 32 requirement identifiers did not appear in revision 0 by name**;
§2 now accounts for all 32, including the five it defers and the eight holes.

#### 12.3 The sequence was inverted

Revision 0 declared storage authority *"SETTLED and not reopened here"*, listed
fourteen §9.B relations as *"UNCHANGED"*, and closed by saying architecture had not
started. Those are architectural decisions taken before the contents and shape
stages they were supposed to follow.

The error was treating the governed contract's **baseline** as the redesign's
**decision**. The contract does settle one thing (§1.3 — payload authority is
internal, not an index over external files). It does not settle which relations a
redesign carries forward. Revision 1 restores contents → shape → architecture, and
§7.2 lists the thirteen relations revision 0 declared unchanged as **not yet
assessed.**

### 12.4 Revision 2 — the annotation pass

Revision 1 was structurally sound and **substantively thin.** It carried the
requirement tags out of the design record's twenty-two lettered sections and left
the owner-defined substance behind — three days of Q&A compressed into summary.
This revision carries it.

Added, each from a design-record section that revision 1 cited but did not reproduce:

| added | from | why it is a requirement, not background |
|---|---|---|
| §3.3 the full non-component asset class — three kinds, target surface, placement context, exclusion by construction, parameterisable content, own rights record, branding default-not-emitted | 3D | A copper logo and a silkscreen logo are different manufacturing objects; a CE mark carries legal conditions on printing |
| §3.3 `convert.rs:50` as one unratified line from `711e0fc1`, discarding mounting holes it built one function earlier | 3O F5 | 87 assets recovered by deleting a guard with no decision behind it |
| §3.4 keepouts — three kinds, `warning` severity, always surfaced; v1 represents the restriction set in 2 of **473 source zone declarations across 228 files** | 3C | v1 models one of three kinds |
| §3.4 courtyard derived, **and modelled twice in v1** | 3C, 3U F4 | A redundant representation of one capability — a Lean defect |
| §3.6 the acquired Gerber X2 `.FileFunction` enumeration, six-of-ten resolution, and the per-layer survival decision for all ten variants | 3V F4, 3S F5 | design record §3R's "target not acquired" blocker is closed; survival is a product decision per layer, not a table lookup |
| §3.6 the measured refactor surface — 133 leaked refs in 23 files across 4 crates, against 157 legitimate boundary refs in 18 | 3R F2 | Bounds the work without understating it |
| §3.10 fabrication constraints — 181 of 1,125 nodes carry a number and a unit | 3O F3 | Capturing the glyph preserves the picture and discards the constraint |
| §4.10 the complementary half-build: typed layers with poor annotation in the library, rich annotation with untyped layers on the board | 3P F1–F5 | This is the structural reason the import refactor cannot settle layer and text work inside the importer |
| §4.11 one per-asset triage record instead of three flags | 3T F5 | R25, R1 and R30 need the same mechanism; the design record says its shape "belongs in the DBV2 specification" |
| §4.6 the three-source BOM join | 3J | Separates what import can deliver from what authoring must |
| §4.7 retention priced per **asset group**, with per-kind figures | 3L F4 | Per-file pricing is low by a large factor |
| §4.7 exactly one reader of per-asset revision history, and the two tables previously miscounted as readers | 3L F2 | Makes §6.2's obligation tractable |
| §6.1 the 22.65% parametric coverage with its family table | 3L F3 | The generate-rather-than-store lever is capped at a fifth, and the largest block is connectors, not ICs |
| §6.1 DBV2-R25's predicate marked **unratified** | 3M, §7 item 10 | A bar graded by the process that executes it anchors nothing |
| §10 the pinned set **enumerated** (10,515) and the deliverable target (10,514) reconciled | 3L F1 | Both are correct for what they count |
| §8 H-9, H-10, H-11 | §7 items 6, 10; 3O F3 | Three real holes revision 1 did not name |

Also corrected: two apparent conflicts in the design record that are **not**
conflicts. Retained source is 153,331,112 bytes — 146.2 MiB and 153.3 MB are the
same measurement in different units. 56,225 padstack **assets** carry 56,227
padstack **revisions**. §5.1 now states bytes wherever the unit could be ambiguous.

Also added: **§11.1, the withdrawn-claims guard.** The design record keeps a log of
33 claims withdrawn during the design work; the fifteen that bear on this
specification's own text are now listed so they cannot creep back. **One already
had:** revision 1 stated that purchasing identity is *"absent data, not sparse
data,"* which is the overstatement the design work withdrew — field population was
measured, and part-like names are a second, unmeasured channel. §4.6 is corrected and
the claim is logged.

Two further guards the measurement discipline required and revision 1 omitted:
**§5.1** now records that 88% is overhead rather than garbage and that no net saving
can be stated until a replacement index is sized; **§5.2** now records that every
figure in it is a Python harness against SQLite and that the **Rust-path cost is
unmeasured**, with both earlier inferences about it struck.

**What revision 2 does not change:** the sequence (§1.1), the order of execution
(§1.2), the three retention lanes (§6.1), and the corrections in §12.1–§12.3.

### 12.5 Revision 3 — the import-shape pass

Revisions 1 and 2 made this specification correct and complete **about the library**.
They did not say what the import must reshape the data **into**, family by family,
which is what makes a converter change targetable. A read-only steward pass measured
all 15,416 corpus files by replaying the converter's own guard predicates in document
order, and validated that model against the census before making any claim: custom-pad
chain reproduced at 35 = 35, 6 = 6, 2 = 2, 204 vs 203, 93 vs 84; clearance 29 = 29;
padless 236 + 87 = 323 vs 322. The residual differences are files that refuse earlier
on an unrelated cause.

**Two corrections to this specification's own text, both material.**

**12.5a — §3.4's courtyard requirement contradicted itself.** *"Courtyard is derived,
not stored"* is right, and taken alone it **gives 13,658+ imported footprints no
courtyard at all**, because the converter supplies `Package.body_dimensions: None` at
`convert.rs:79` and for many of these assets the courtyard artwork is the only body
evidence in the source. §3.4 now requires **both** a stated body-dimension derivation
**and** retention of the source contour until one exists, with H-12 naming the
derivation decision. This is the highest-leverage unresolved item in the import
question: it is worth 154 refusals and either zero new geometry types or one.

**12.5b — the "publication route cannot run as written" claim is REFUTED.** Measured
against the live catalog, that route **has already run**: `workspace_transactions`
holds an `import` transaction taking generation 2→3 whose request names a `.sqlite`
candidate with a selection. The directory-expecting exporter is real but is **not on
that route** and is called only by one unrelated CLI. The defect belonged to one
*proposed* middle step, and that step is unnecessary. §10 now records the real route
and the three things actually in the way — none of them a code gap, and the largest
being that the 13,658-footprint corpus **has never been staged into a store** (the
biggest staged store on disk holds 9,108).

That same pass narrowed **§4.8**: `migration::begin`'s generation-0 gate blocks **bulk
re-migration**, not `Request::Import`, so an earlier reading — that improving the
converter *"can never reach the installed assets"* — was too strong. Assets can be
added; what cannot be done is re-shaping the 3,144 already installed. R4 stands on
that narrower ground.

**Added: specified native shapes for the thirteen refusal families.**

| added | assets | why it is a shape decision and not a converter fix |
|---|---:|---|
| §3.9 silent field loss on **accepted** assets | all | Invisible to every refusal count; permanent once source is dropped |
| §3.4 courtyard derivation input + retained contour | 154 | The derivation has no input at import |
| §3.4 keepout `LayerSpan` in function and relative position | 50 | The blocker is the plural `(layers …)` field, not the restriction set |
| §3.6 layer function carries its output policy | 102 | Text intent and uncertified-curve admissibility are **one** property; specifying both separately is a Lean violation |
| §4.11 refusal granularity | 52 free | Changes the reachable ceiling, costs one sentence |
| §4.12a `PadstackClearancePolicy` | 29 | No clearance field exists on `Padstack`; it is the observed first refusal on all 10 fiducials and the complete blocker on 9 (§9.1 cond. 3) |
| §4.12b `PadstackBore` + `bore_offset_nm` | 133 | Datum describes this slot for an **unplated** hole and cannot for a plated one |
| §4.12c `PolygonLand`'s four properties | 366 | One coherent rework of one type, entirely unspecified before now |
| §4.12d an unnamed copper land is legal | — | Makes families #1 and #3 **one decision**, which the eight-fix framing hid |
| §4.13 `BoardProfileContribution` | 102 | The only item crossing library → board authority; needs a numbered decision (H-14) |

**Two misnamings corrected in the cost model**, both of which would have sent
converter work at the wrong thing: the *"compound or stroked copper boundary"* cause
(44) is reached by **zero** files via its compound condition and by all of them via a
nonzero `gr_poly` width; and the keepout blocker is a field **name**, not a
restriction set.

**Arithmetic the owner should hold onto.** The eight fixes total 1,292 and land at
**14,950 — 50 short of 15,000.** The cheapest route over the line is the eight plus the
84-asset anchor-shape enum (**15,034**); a sensible target is the eight plus the five
largest tail causes (**15,194, 98.6%**). **15,416 is not reachable** — printed census
rows sum to 1,754 against an authoritative 1,758, so four causes are unexamined
singletons, and at asset-level refusal granularity the ceiling is 15,364 (99.66%).

**What revision 3 does not change:** the sequence (§1.1), the order of execution
(§1.2), the retention lanes (§6.1), and §12.1–§12.4. **No converter work is authorized
by anything in this revision** — PM011 still freezes imported KiCad conversion, and
every shape above is a specification obligation, not a change order.

### 12.6 Revision 4 — the owner review, applied to the requirements

Revisions 1–3 were reviewed against the recorded DBV2 requirements. **The corrections
below are applied to the requirement definitions and the acceptance tests themselves,
not recorded in this history alone** — a revision note does not stop an implementer
building from a wrong requirement.

**Three directed corrections.**

**1. The capture target was too low to satisfy the requirement (§9.1, R1, H-7).**
§9.1 could pass with 10,001 additions — **13,145 total** — while the recorded objective
is **more than 15,000 total footprints in DBV2 shape.** §9.1 now carries a **staged
bar**: the 10,001 floor is kept as an interim milestone, and the capture objective is
**≥15,001 distinct native footprint identities**, with the counting unit defined and
**capture, picker visibility and engineering support reported separately** so a
placeable-but-unsupported asset cannot be counted as delivered. **Baseline survival is
now reported per identity**, with losses listed individually. The §12.5 forecasts of
15,034 and 15,194 are marked **projections, not evidence** — they are built from
first-refusal counts, a second failure can surface once the first is fixed, and 15,034
leaves 33 of margin against 15,001. **H-7 is CLOSED** against the recorded decision —
maximal capture, then curation — so R1 is graded on capture and the shipped count is an
output of rework.

**2. A real net tie corrected two tests that would have destroyed data (§9.5 cond. 29,
30).** Specimen
`/usr/share/kicad/footprints/NetTie.pretty/NetTie-3_SMD_Pad2.0mm.kicad_mod`, verified
2026-11-25: line 59 declares `(net_tie_pad_groups "1, 2, 3")` and line 58 declares
`allow_missing_courtyard` among three `attr` tokens.

- **Condition 30 was wrong.** It required every imported footprint to have a courtyard.
  Measured: **205 corpus files declare `allow_missing_courtyard` and all 205 carry no
  courtyard artwork.** The condition would have written a fabricated clearance over 205
  deliberate engineering waivers. §3.4 now carries **four typed courtyard states** —
  `waived`, `inherited`, `derived_verified`, `unresolved` — and condition 31 grades per
  state. `derived_verified` requires **both** inputs verified, because an inferred body
  and an unverified density class cannot validate one another.
- **Condition 27 was insufficient.** It let a net tie import with a finding while
  **dropping the pad group that makes it correct.** It now has two levels: the declared
  pad group is **carried as typed data**, and before a net tie counts as
  engineering-supported, **DRC must distinguish the declared intentional connection from
  an accidental short** — with a negative control, since blanket suppression inside a
  footprint would otherwise pass.

**3. Symbol deduplication threatened electrical identity (R11, §3.2).** §3.2 described
11,818 symbols as *redundant*. The signature compares **drawing geometry only**; an
audit of installed pins inside those groups found **434 groups / 4,260 symbols**
differing in pin assignment or anchor tuple. Verified in `Transistor_FET.kicad_sym`:
**2N7000** has pin 1 = S and pin 3 = D; **BS107** has pin 1 = D and pin 3 = S —
identical drawing, opposite source/drain. R11 and §3.2 now state that a signature match
is a **reuse candidate, never a redundancy**, that pin numbering, electrical roles and
the pad map live on **Unit and Part and never on the shared drawing**, and new condition
**32** uses that pair as a standing regression with a negative control. The 11,818 is
restated as the size of a candidate pool, not a saving.

**Reconciled from the independent review.**

| finding | applied where | what the test now proves |
|---|---|---|
| 3D **scale** is independent of pose; a 6-DOF transform loses it | §3.8, cond. 11 | Nine authored values per model — offset, rotation **and XYZ scale** — compared after round-trip. Verified: 7 corpus footprints carry non-unit scale and `Oscillator_SMD_TCXO_G158` is **non-uniform (0.95, 1.08, 1.0)**, which is the case that detects a single-factor implementation. Dangling references (7,354 of 14,817) survive as recorded facts |
| Shipment test exercised picker dedup only | §9.3 cond. 17 | Graded **per shipped revision**: an applicable origin verdict with non-empty basis, and proven **exclusion** of missing / stale / pending / failed verdicts; source bytes and importer absent **while every native dependency still resolves** |
| Entity siblings treated as approved alternates | §4.6, cond. 6 | `qualification_state` is per Part; **only `approved` appears as an alternate**, proven on a BOM carrying an approved and a **disqualified** Part under one Entity |
| R17 tested as a string rule | §4.6 | Identity is accepted on **independent evidence** and refused on inference, whatever the string looks like — a symbol-name equality test is wrong in both directions |
| First-write validation marked both deferred and open | §8 H-15 | Resolved to **OPEN**, with the imported-corpus and newly-authored cases separated |
| A copper fiducial was allowed to prove padless support | §9.1 cond. 4 | **Two distinct cases**: a true zero-copper graphic (one of 236) and a hole-only mounting footprint (one of 87), with remaining refusal causes reported |
| Repeatability did not prove override survival | §9.3 cond. 12 | Override survives a revision that **edits** its element; a **removed** element reports as orphaned; **equal-looking twins** do not swap overrides |
| Unknown-field preservation only on untouched round-trips | §9.3 cond. 14 | An older reader **edits a known field** and preserves every unknown one |
| R15 described as both assessed and decided | §5.2, §7.1 | **One disposition, owned by §5.2**: the split is ADOPTED on 16.7× for row-fetching queries, is ~1.17× on a scan and **nil** under a covering index; §7.1 defers rather than re-deciding |
| Rule-area evidence mixed cohorts and units | §3.4, cond. 18 | **Recounted:** 473 footprint-level zone declarations across 228 **source** files; the retired 1,352 was a `(zone` substring also matching `(zone_connect` in 1,138 files — a pad thermal-relief policy, not a rule area. The installed store now carries its own separate measurement |
| The 50 + 2 degenerate assets double-counted | §4.11 | Stated as **already inside family #8's 154** and therefore inside the 1,292; the rule changes *how* they are recovered and what the ceiling means, not the total |
| The ceiling asserted as a limit | §9.1, §4.11 | The four unprinted causes are an **evidence gap** — a 100% impossibility claim requires re-running the census without the top-45 truncation |
| Publication finding both retracted and repeated | §10 | Stated **once**: the proposed route's exporter step was genuinely incompatible, the available selected-SQLite import skips it, and the full-scale outcome stays **unmeasured** |
| §3.1 depended on a gitignored scratch file | §3.1 | A **normative per-kind field inventory** is carried in the specification, including padstack bore/plating/clearance, Unit swap groups, Symbol pin decorations and Part pad maps; it governs over the design record where they differ |
| Constraints advertised as checkable | §3.10 | A machine-evaluable constraint carries **typed magnitude, unit, comparison and feature references**; anything less is captured as annotation and **not** claimed as DRC support |
| Filename-derived parametric cohort as automatic pass | §3.2, §6.1 | The `Pin1Left`/`Pin1Right` pair shows a name- or geometry-derived cohort cannot establish electrical equivalence; the 3,492 cannot serve as an automatic origin pass |

**What revision 4 does not change:** the sequence (§1.1), the order of execution
(§1.2) — specification → DBV2 implementation → import — the retention lanes (§6.1),
and §12.1–§12.5. **The changes remain uncommitted**, per the owner's standing hold, and
**no converter or publication work is authorized** by anything here; PM011 and the
catalog-mutation hold remain in force.

### 12.7 Revision 4 reconciliation — four discrepancies in the operative text

Revision 4's corrected capture, courtyard, net-tie and symbol-reuse requirements stand
unchanged. These four were internal inconsistencies between a section and its test, or
a measurement error, and are corrected **in the operative text**, not noted here only.

**1. Purchasing identity contradicted itself across §4.6 and condition 6.** §4.6 says
an identity is accepted on independent evidence and refused on inference *"whatever the
string looks like"*; condition 6 still required that an MPN equal to a symbol name be
**refused**. A string rule is wrong in both directions. Condition 6 now runs **the same
MPN string twice** — accepted with independent corroborating evidence, refused when the
only warrant is the symbol name — so what is graded is the **evidence**, and an
implementation that refuses on string equality now fails. Condition 5 gained the
required Entity case: one **`approved`** and one **`disqualified`** Part under one
Entity, with only the approved one listed as an alternate.

**2. §4.11 still let a net tie import on a finding alone, which condition 28 fails.**
§4.11 now adopts condition 28's vocabulary explicitly: **capture requires the typed pad
group**; an `unsupported_source_feature` finding alone **fails capture**; engineering
support additionally requires the positive and negative DRC cases. The finding is the
fallback for features with **no native representation** — the 12 `group` assets — never
for data this specification requires. Measured: **39** corpus files declare
`net_tie_pad_groups`, 25 of which refuse on that cause today.

**3. The keepout figure was wrong and mislabelled. Recounted over all 15,416 source
files:** **473 footprint-level zone declarations across 228 source files.** The retired
**1,352** came from matching the substring `(zone`, which also matches **`(zone_connect`
in 1,138 files** — a *pad's thermal-relief policy*, not a rule area. The §3.4 table also
attributed the source figures to the installed store. The table now gives every cohort
its own measurement and names the method, the installed store is measured separately in
its own database (**0** payloads carrying a copper-pour keepout; **267** containing any
`keepout` token, flagged as a substring **upper bound**), and condition 18's baseline is
restated as 2 of **473**.

**4. Clearance is the observed first refusal on the fiducials, not the whole blocker.**
Measured across `Fiducial.pretty`: 9 of 10 members need only the clearance policy;
**`Fiducial_Cross_1.5mm_Mask2mm`** carries an unnamed `smd circle` with
`(clearance 0.975)` **and** an unnamed `smd custom` pad with `(clearance outline)`,
`(anchor circle)` and `(primitives …)`, so it additionally needs §4.12c/§4.12d on a
separate converter path. **A clearance fix alone recovers 9, not 10.** §9.1 condition 3
and §4.12a now say so, and the recovery test remains **successful import and
placement** — reporting "clearance fixed" while the cross still refuses does not pass.

**Unchanged:** the sequence (§1.1), the order of execution (§1.2), the retention lanes
(§6.1), and §12.1–§12.6. **Still uncommitted**, per the standing hold; **no converter or
publication work is authorized** here.

### 12.8 Revision 5 — three design-session findings recovered

The session that produced the design record with the owner audited this specification
and reported three items from §3O–§3V that had not survived into it. **Every code claim
below was verified first-hand against `crates/`, not accepted on report**, and one of
them turned up a fifth precedent the audit did not cite.

**NOTE — item 1 below was corrected twice after it was first applied. §3.6 and
condition 33 carry the surviving version; the two withdrawn consequences are recorded
there so neither returns. The short form: the mechanism was real, the
`require_fabrication` consequence was not, and the actual defect is a report keyed on a
KiCad layer NAME, which R29's own compliance silences.**

**1. The withholding mechanism was entirely absent, and it is an acceptance gap rather
than missing prose.** `unassigned_mechanical` and `require_fabrication` occurred **zero
times** in 2,513 lines. This is the current-state behaviour R29 exists to replace:
`footprint_drawing.rs:274` diverts an unresolvable drawing's geometry into
`projection.unassigned_mechanical` and `continue`s, so it never reaches
`projection.graphics`. Verified: `native_board_graphics.rs:111-116` reports it
**ungated**, while `gerber/artwork.rs:37` (the message) and `:50` (the bail) are **both
gated on `require_fabrication`** — so the ungated fabrication run drops geometry and
says nothing. R29's verification was *"zero KiCad layer literals,"* a **vocabulary**
test a silently-withholding implementation passes. §3.6 now documents the mechanism and
**§9.4 condition 33** requires withholding to be observable, with the gerber path
reporting identically with and without the flag and a negative control against today's
code.

The audit also supplied the correction history, which this specification records rather
than repeats: the original claim — *"no product code reads `unassigned_mechanical`"* —
was **withdrawn** because its grep was scoped to `crates/engine/src/` while its
conclusion was product-wide. The readers do exist; the defect is the gate.

**2. `IPC-SM-817A` was never named and §3.5 carried a stale "unmeasured."** The
standard is **"General Requirements for Dielectric Surface Mounting Adhesives"** (Rev A
12/14), and it specifies **material qualification properties and no geometry at all** —
which is precisely *why* `{ uuid, face, center, diameter_nm }` is sufficient. The
question was **answered in the negative**, not left unmeasured, and the schema's
justification is that answer. §3.5 now names the standard, cites
`docs/standards/IPC_SM_817_ADHESIVES.md`, records that acquisition is **NOT
RECOMMENDED** so the absent source text is a decision rather than a gap, and states
that IPC gives **no reason** for the "No Longer Maintained" status — the obsolescence
account is **the owner's attributed engineering judgement and is not cited as a sourced
finding.** §3.5's refusal to make a *process* claim from the corpus is kept verbatim;
it was the *schema* claim that had an unused basis.

**3. R31's "not a new mechanism" argument was never assembled, which exposed a settled
directive to being gated as new.** Verified at `pool/footprint.rs`: `Footprint` already
carries **four** typed process features — `pour_keepouts` :80, `mounting_holes` :82,
`stencil_windows` :84, `mask_openings` :86 — and `ProcessOpening` (:64) is
`{ uuid, face: StencilFace, center, rotation, aperture }`, structurally almost identical
to R32's record. **Found additionally, and not in the audit:**
`Footprint.process_basis: Option<ProcessBasisSelector>` at **:110** — the existing home
for the material half, which makes the material/geometry split a use of current
structure rather than a proposal. §3.5 carries the chain and §8 H-14 now states the
contrast explicitly: the new-mechanism gate applies to §4.13 alone, and R31/R32 need no
numbered decision. The same four precedents are also what make §3.4's courtyard change
a **deletion** — `courtyard` :89 and `additional_courtyards` :92 already coexist with
the layer variants.

**Minor items, both taken.** §11 now states the two scope rules as rules — *a grep's
`-r` path is the claim's scope*, and *a harness's output limit is part of the claim's
scope* — so a context-cleared reader inherits them instead of rediscovering them. §3.1
now explains that the per-kind inventory is **carried** rather than cited because the
design record sits under gitignored `.datum/` (`.gitignore:84`, tracker row
`dat-v2-design-untracked-home-786p`).

**A dependency this revision introduces and flags rather than hides:**
`docs/standards/` is present on disk and **untracked in git** — verified: not ignored,
but `git ls-files docs/standards/` returns nothing. A clean checkout lacks every note
now cited there. Committing it is an owner action.

**Unchanged:** the sequence (§1.1), the order of execution (§1.2), the retention lanes
(§6.1), and §12.1–§12.7. **Still uncommitted**; no converter, publication or refactor
work is authorized here.

### 12.9 Revision 6 — the withholding consequence, corrected twice

Revision 5's finding 1 was reported by the design-record session, applied, then
**corrected twice** — once by that session and once here. The mechanism it described was
real both times; the product consequence drawn from it was wrong both times. The
surviving version is in §3.6 and condition 33.

**What was withdrawn, in order.**

1. *"No product code reads `unassigned_mechanical`; nothing surfaces it to a
   designer."* Withdrawn before Revision 5 — the grep was scoped to
   `crates/engine/src/` while the conclusion was product-wide.
2. *"With `require_fabrication` false the gerber path drops mechanical geometry
   silently."* Withdrawn in Revision 6. **Measured caller map over `crates/`:** the only
   `false` caller is `artwork.rs:60`, inside `silkscreen_artwork`; `layers.rs:630`,
   `mechanical.rs:326`, `mechanical.rs:404` and `mechanical/graphic_comparison.rs:94`
   all pass `true`. Every caller that plots mechanical layers both reports and bails, and
   `unassigned_mechanical` never holds silkscreen layers — so the silkscreen path not
   reporting mechanical withholding is **defensible, not defective.** Had condition 33
   shipped as first written, it would have required a silkscreen export to report
   geometry irrelevant to the run.
3. *"Silkscreen arcs produce range findings, so a silkscreen arc is silently dropped
   from the silkscreen gerber."* Withdrawn here, and this one was checkable in one read:
   `ArtworkRangeFinding.role` takes **exactly four values** — `F.CrtYd`, `B.CrtYd`,
   `F.Fab`, `B.Fab` — and every other layer returns `None`. **There is no silkscreen
   role.** A silkscreen arc out of range takes the `geometry.validate()` path and
   **errors**, which is loud, not silent.

**The defect that survives, and it is sharper than either withdrawn version.** All four
role strings are **KiCad name literals**, and the filter at `artwork.rs:26-33` keeps a
finding only when the stackup has a layer of that id, typed `Mechanical`, **whose
`name` case-insensitively equals the role**. So the withholding report is keyed on the
board's stackup layer being literally named `F.Fab` or `F.CrtYd`. **A board using
Datum's own layer-function vocabulary — which is exactly what DBV2-R29 mandates — fails
that comparison, the finding is discarded, and the geometry is withheld with no report
and no bail even with `require_fabrication = true`.**

**R29 compliance silences an existing fabrication-safety report.** That is the same
defect class as §3.6's unbounded alias list — *standards-compliant naming is what
breaks it* — in a worse form, because the alias list degrades a lookup while this
silences a safety report. The remap must carry the reporting path with it. Condition 33
is re-aimed at that, with the silkscreen counter-case written in so the condition cannot
over-reach, and its negative control is explicitly marked **predicted, not measured**;
the `qha1.3` fixture that would settle it needs a native project and a guarded build and
is in progress elsewhere.

**Two scope rules added to §11 from this exchange**, both earned: *a substring match's
token boundary is part of the claim's scope* (the `(zone` / `(zone_connect` artifact,
with 14 files carrying both), and *a similarity measurement yields candidates; only a
comparison over the field carrying the meaning yields equivalence* — which now has two
recorded instances, the withdrawn "~20 shared padstacks" and the corrected "11,818
redundant symbols."

**The lesson this specification records about itself:** three statements of one defect
were produced from correct local code readings, and two were wrong because the step from
*what this line does* to *what the product does* was not measured. §11's first rule
exists for exactly that step.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.8. **Still uncommitted.**

### 12.10 Revision 7 — exposure narrowed per caller, and the severity answered

Revision 6 named the right mechanism and over-stated its reach. Corrected here, on an
enumeration rather than a reading.

**The silencing is reachable only when `selected_layer` is `Some`.**
`Option::is_some_and` returns `false` for `None`, so the guard at `artwork.rs:26-33`
never fires on a `None` selector: every finding is pushed and `:50` bails. Revision 6
said the geometry is withheld *"even on a mechanical run with `require_fabrication =
true`"*, which is true of three callers and **false of the fourth**.
`gerber/layers.rs:630` passes `None` and is **immune**. It sits in
`preflight_process_set`, which exists to *"resolve every planned process adapter before
any set artifact or journal mutation."*

That mattered concretely: Revision 6's fixture offered `mechanical.rs:326` **or**
`layers.rs:630` as the graded path. The second cannot exhibit the defect, so it would
have reported correctly and read as a **pass**, retiring condition 33 against a path
immune to what it tests. Condition 33 now names `mechanical.rs:326` via the single-layer
CLI command as the graded path and moves `layers.rs:630` into the controls.

**And the severity question is answered — by enumeration, not by the pending runtime
fixture.** If every fabrication flow passed preflight, this would be a reporting-site
inconsistency. It does not:

- `gerber/set_export.rs:15` calls preflight **before** its per-layer export at `:64` —
  **protected**.
- `manufacturing/scope.rs:51` calls preflight — **protected**.
- **`gerber/layer_commands.rs:73`, `ProjectExportGerberMechanicalLayerArgs::run` — a CLI
  command a designer invokes directly — calls the single-layer mechanical export with no
  preflight at all** (zero `preflight` occurrences in that file), reaching the exposed
  `mechanical.rs:326`.
- `manufacturing/match.rs:154` likewise, with no preflight in that file.

**So it is a data-loss hazard, not an inconsistency.** A designer exporting one
mechanical layer from an R29-compliant board receives a gerber missing the arc and no
indication anything was withheld.

**The instrument, now a standing rule in §11.** Four statements of this defect have been
produced from locally correct code readings, and three were wrong. Each error was the
same step: from *what this line does* to *what the product does*. Each correction came
from the same instrument — **enumerate the callers and read their argument values**, then
enumerate those callers in turn. Reading `board_artwork` showed what the gate does;
enumerating its five callers showed which are exposed; enumerating *their* callers showed
a designer reaches an exposed one unguarded. §11 now carries that as the concrete form of
its first rule, so a context-cleared session inherits the instrument rather than only the
warning.

**Still predicted, not measured:** condition 33's negative control. The `qha1.3` fixture
is in progress elsewhere with four runs over two boards — the Datum-named single-layer
export, a `F.Fab`-renamed control, the `None`-selector preflight control, and the
silkscreen counter-case. The word "predicted" is replaced only by observed stdout,
stderr, exit codes and flash counts.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.9. **Still uncommitted.**

### 12.11 Revision 8 — not silent: an unconditional report three frames up

Revision 7's mechanism survives; its **consequence was wrong for the fourth time**, and
the correction came from applying §11's caller rule to a function that had been read
twice without anyone asking who calls **it**.

**The report exists and is unconditional.** `load_output_board_and_model`
(`gerber/artwork.rs:116-118`) prints every `ArtworkRangeFinding` to stderr with no
`require_fabrication` gate, no `selected_layer` filter and no stackup-name comparison;
`load_output_board` (`:88`) is a thin wrapper; and **all 31 CLI load sites across 11
files** go through one of the two. `mechanical.rs:284` loads and prints before `:326`
makes the exposed call.

**So the name comparison controls ESCALATION, not reporting.** With the layer named
`F.Fab` the finding survives the filter and `:50` hard-fails the export. With Datum's own
layer name the finding is discarded, `:50` never fires, and the export **succeeds and
writes a gerber missing the geometry**, the stderr line being its only trace.

**R29 compliance downgrades a hard fabrication stop to a stderr warning on a successful
export.** Still a real defect, still a genuine R29 consequence — a *completed* artifact
missing geometry is worse than a refused one — but **not silent data loss.** Revisions 6
and 7 said "no report," which was false, and had condition 33 shipped claiming silence
the first person to run it would have seen the stderr line and discarded the whole
condition.

**Condition 33 is re-aimed at the escalation and split.** It now grades **exit code and
whether an output file is written**, not whether a message exists, with stdout and stderr
captured separately because the finding turns on a message going to stderr while the
command returns success. The separable question — **whether that stderr line reaches any
designer surface at all** — became **§8 H-16** rather than being folded in: stderr is not
a designer surface, CLAUDE.md's usability doctrine makes reachability the product
question, and the GUI has an ungated notice for `unassigned_mechanical` with **no known
equivalent for range findings.**

**Four versions, three wrong, one instrument.** Versions 1 and 2 were the design-record
session's, version 3 was this session's, version 4 the design-record session's again.
Every one was a locally correct reading of the function in front of it, and every error
was the same step — from *what this line does* to *what the product does* — taken without
enumeration. §11's rule is accordingly broadened from "enumerate the callers" to
**"enumerate the callers of every function in the path, the loader included."** The
narrow form would not have caught this one, because the gate that mattered was three
frames above the gate being studied.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.10. **Still uncommitted**, and condition
33's negative control remains **predicted, not measured.**

### 12.12 Revision 9 — protection is four states, and the stopping condition

Two refinements from the design-record session, both verified here per site.

**1. `manufacturing/scope.rs:51`'s preflight is CONDITIONAL.** It runs inside
`if let Some(plan) = &self.gerber_plan`, so a manufacturing export carrying no gerber
plan skips it and reaches its per-layer exports unguarded. Revision 7 recorded
set-export as uniformly protected; that is true of `set_export.rs:15`, which calls
preflight unconditionally, and **false** of the manufacturing projection path. §3.6 now
carries **four** protection states.

**2. `manufacturing/match.rs:154` is exposed but its consequence differs.** It exports to
a temp path, reads it back at `:159`, deletes it at `:161` and panelizes the result — so
missing geometry corrupts a **comparison input**, not a shipped artifact. Recorded as
exposed, explicitly **not graded** by condition 33, because conflating it with the
designer-facing command would make the condition grade two different harms with one test.

**3. §11's stopping condition, which is the durable lesson.** The instrument is not
"enumerate the callers" — that framing was already too narrow twice. The four corrections
landed at **three different depths**: one function's callers (which paths are exposed),
the callers' callers (whether a designer reaches one unguarded), and the **loader's**
callers (whether anything is reported at all). Nobody knew in advance how far out the
answer lived. §11 now states it as: **keep going outward until the conclusion stops
changing** — a claim is ready when one more frame outward changes nothing, not when the
reader feels satisfied.

**Build posture, recorded as the right call.** The `qha1.3` fixture needs a native
project with two stackup variants and a guarded `datum-eda` build. The design-record
session is putting that build to the owner rather than spending owner compute on its own
authority while the specification is the thing being waited on. **Condition 33's negative
control therefore stays "predicted from the code, NOT yet measured,"** and that is
honest as written. Everything the condition rests on is enumeration, independently
verified in both sessions:

- the four `ArtworkRangeFinding` roles are KiCad literals and the filter compares the
  stackup layer **name**;
- exposure is per caller, `layers.rs:630` immune and `layer_commands.rs:73` exposed;
- a designer reaches the exposed path directly and unguarded, so the hazard is real;
- the load-time `eprintln!` is unconditional across all CLI load sites, so the stackup
  name controls **escalation**, not reporting.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.11. **Still uncommitted.**

### 12.13 Revision 10 — adhesive data preserved, projection authority named, re-import made real

Three owner findings, each applied to the operative requirement and its test. Revision 5
corrections are retained unchanged.

**1. §3.5 was instructing the importer to DESTROY the data R32 exists to hold.** It said
*"generated glue dot — delete the geometry, flag the asset"* for 56 files. That text
predated DBV2-R31/R32, which make a glue dot a **typed process deposit**; deleting it
destroys exactly what R32 specifies a home for. **Removing the vocabulary is correct for
all 82; removing the geometry is correct for none of them.**

**The classification was also wrong, and a fresh scan corrects it from two classes to
three.** Re-scanned 2026-11-25 with a balanced-paren node walk over all 15,416 corpus
files — the earlier regex pass had failed silently — and cross-tabbed against
`(generator)` with **zero exceptions**:

| class | files | producer |
|---|---:|---|
| filled adhesive drawing — a real glue dot | **56** | `kicad-footprint-generator` |
| unfilled outline rings — a body feature misfiled | **25** | `pcbnew` |
| **no adhesive drawing at all; four RULE AREAS referencing `F.Adhes`** | **1** | `pcbnew` |

The previous "26" was 25 + 1. The one is
`Sensor.pretty/SPEC_110-xxx_SMD-10Pin_20x20mm_P4.0mm.kicad_mod`, whose four zones carry
span `"F.Cu" "F.Adhes" "F.Paste"` with `(keepout (tracks not_allowed))`. There
`F.Adhes` is a **member of a mixed layer span on a rule area**, not artwork — so a remap
that drops the adhesive layer without reading layer spans **silently narrows four real
track keepouts.** It is now the required specimen for both condition 18 (keepout layer
span) and new condition 34 (adhesive preservation), because it is where the §3.4 and
§3.5 work collide in a single asset.

**The standards claim is narrowed to what the evidence supports.** The register records
that **no document was acquired and nothing is held in `source/`**; what was read is the
freely published table of contents — *"the requirement VALUES were not read; only
headings."* A complete TOC **can** establish that the standard has no geometry
*section*; it **cannot** establish everything the standard requires inside its sections.
So `{ uuid, face, center, diameter_nm }` is recorded as a **project decision informed by
the standard's structure and consistent with it**, not as a derivation from its
requirements. §3.5 claims the former and explicitly not the latter.

**2. §4.9 and §4.11 contradicted each other, and grading exposed it.** §4.9 projects
every metadata column from the immutable payload; §4.11 makes `asset_triage`
authoritative for the origin verdict. Reviewing an unchanged revision from `pending` to
`pass` changes **no payload byte**, so a payload-only rebuild would reset the verdict and
**silently discard the review.** §4.11 now names **two authoritative inputs** — payload
for content-derived columns, `asset_triage` for every criterion's state and basis — and
states why the verdict cannot live in the payload: it is a statement *about* a sealed
revision, and writing it in would change the content hash that §6.2 keys refusal
suppression on. Condition 15 now grades the sequence end to end: grade `pending` → `pass`,
confirm the digest is unchanged, rebuild, and require the verdict and basis to survive —
with a payload-only implementation required to **fail**. Shipment (condition 17) now
requires an **affirmative `pass`** and proves exclusion of `not_applicable` alongside
missing, stale, pending and fail — `not_applicable` being the one an "absence of failure"
gate would wrongly admit.

**3. Condition 16 could pass with nothing at stake.** A bulk re-import succeeding in a
populated store proves nothing if that store holds no refined asset and no pinned board.
It now requires all three present together — a changed upstream footprint, a local
refinement, and a board pinned to the earlier revision — and verifies four outcomes: the
new upstream revision becomes available, the local refinement survives unoverwritten,
the pinned board reopens with its original geometry (R12), and a repeated import creates
no duplicates. This is what makes R4's "re-import is an ordinary operation" a designer
claim rather than a database one.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.12. **Still uncommitted.**

### 12.14 One root, two artifacts, two sessions

Recorded as a finding about the process rather than the schema, because it is the only
defect class in this specification that review was structurally unable to catch.

The *"delete the geometry"* instruction for the 56 genuine glue dots existed in **both**
this specification (§3.5) **and** the design record (§3T Finding 3), written by two
different sessions on the same day DBV2-R31 and R32 superseded it. Both copies survived
every subsequent pass. The owner caught it **twice, in two artifacts, from one root** —
which is a stronger result than either instance, because it shows the failure is not a
lapse in one document but a missing step in how a superseded decision propagates.

Both artifacts are now corrected: capture all 82 adhesive assets as data, delete the
**layer** from the vocabulary, delete **nothing** else. DBV2-R30's *"removing the
geometry is correct for 56"* is **withdrawn in both.**

**The same shape had already occurred once**, in §3.4's courtyard requirement (§12.6),
and it too was owner-caught. Two instances, one root cause, zero caught by review — so
§11 carries it as the sixth standing rule, and it is the only rule there that is not
about measurement.

**A related correction at the source.** The IPC-SM-817A note's Finding 2 heading
asserted *"the standard specifies NO deposit geometry"* while its own body recorded that
requirement **values were never read, only headings**. A heading claiming more than its
body supports is where an over-read begins, and this specification duly over-read it
(§12.13). The note's heading is now narrowed at the source to match what the evidence
carries, and R32's geometry-only record is stated in both places as a **project decision
informed by the standard's structure**, not a derivation from its requirements.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.13. **Still uncommitted.**

### 12.15 Revision 12 — the forecast corrected by destination kind, and two tests that could pass while losing data

Three owner findings, each applied to the operative clause rather than noted.

**1. The 15,001 forecast counted graphic assets as footprints.** §12.5's 15,034 was
computed as if every source file becomes a footprint; §3.3 assigns graphic assets to
their own kind, so a logo that imports successfully does not increment the footprint
count. Measured: **92** of the 236 no-pad source files are named `*Logo*` — KiCad 28,
OSHW 24, six each of FCC, UKCA, CE, ESD, RoHS, WEEE, plus 4 singletons — and **all 92
sit in the padless cohort fix #1 unlocks.** Deducting them leaves **14,942**, which is
**59 short** of the bar, before any further refusal.

**And 14,942 was an upper bound, not an estimate.** The destination kind of the
remaining **144** no-pad files is unassigned — 115 further `Symbol.pretty`, 19
`Calibration_Scale`, 7 `Heatsink`, 2 `Panelization`, 1 `Battery`.

**Those shortfall figures were themselves withdrawn in revision 14 (§12.17) and §9.1 no
longer carries them.** They were anchored on 15,034, which §11 marks as a projection
rather than evidence and which §12.15 itself identifies as having miscounted graphic
assets — so the arithmetic rested on a withdrawn anchor. What §9.1 keeps is the
**measurement**: 236 no-pad files, 92 of them logos, 144 unassigned, 87 `np_thru_hole`
footprints.

The logos stay in the **source-capture** total — capture is graded over all 15,416
files — and §9.1 reports **per destination kind** so a graphic asset is never counted
toward the footprint bar. Closing the gap needs additional **footprint-kind** candidates,
available only from the remaining ~382-asset printed tail, every figure of which is a
first-refusal count. **No route to 15,001 native footprints is demonstrated by any
figure in this specification.** The bar stands and the forecasts do not meet it.

**2. Condition 34 preserved the right three classes and could still lose the data inside
them.**

- **The deposit extent was undefined.** Measured on
  `Crystal_SMD_5032-2Pin_5.0x3.2mm`: `(end 0.4 0)`, `(stroke (width 0.1))`, `(fill yes)`
  — radius 0.40 mm, stroke 0.10 mm, so the **painted** deposit is **0.90 mm** while
  twice the radius is **0.80 mm**. §3.5 now specifies
  `diameter_nm = 2 * radius + stroke_width`, and condition 34 requires the literal value
  **900000** with **800000 as a named negative control** — the value a
  twice-the-radius implementation produces, wrong by 11% of the deposit, and
  indistinguishable from correct by any schema or geometric check.
- **The sensor test checked one restriction of five.** Measured: each of the four zones
  carries `(tracks not_allowed) (vias not_allowed) (pads not_allowed) (copperpour
  not_allowed) (footprints not_allowed)` — **20 explicit prohibitions across the four
  polygons.** A track-only check verifies 4 and misses 16. Conditions 18 and 34 now
  require all five kinds per polygon plus the `"F.Cu" "F.Adhes" "F.Paste"` span, and name
  the v1-shaped single-kind `CopperPourKeepout` as the implementation that would pass a
  weaker test.

**3. The two-input rebuild correction was applied to the test but not to the rule.**
§4.11 and condition 15 already required both the payload and the revision-specific
`asset_triage` record, while **§4.9 and the R5 row in §2 still told the reader to rebuild
everything from the payload.** An implementer reading the rule rather than the test would
have built the defect the test catches. Both clauses are corrected in place: §4.9 now
states the two authoritative inputs and why a payload-only rebuild is **incomplete rather
than stale**, and R5's verification names both inputs and points at condition 15.

**This is the third instance of the sixth standing rule** (§11): a clause left standing
after a later decision superseded it. The first two were destructive instructions; this
one was a stale **rule** that contradicted its own test. Same root — a decision applied
at one site and not grepped for at the others.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.14. **Still uncommitted.**

### 12.16 Revision 13 — import-tooling contamination removed, and a coverage gap it exposed

The design-record session audited this specification for import-tooling contamination at
the owner's request and reported three findings. **All three are accepted.** The test it
applied is the right one: representing data the source carries is a schema matter, while
route selection, CLI invocation, config prescription and campaign yield planning are the
importer determining the deliverable.

**1. R1's acceptance bar was derived from converter-fix selection — the V1 failure mode
at the acceptance layer.** §9.1 condition 2 computed the bar's reachability from §12.5's
forecast, deducted reclassified logos, and then named which tail causes to attack and what
each might yield. **Whether DBV2 passed R1 therefore depended on which converter fixes
landed.** CLAUDE.md is explicit that a bar is fixed outside the work it grades and that a
bar authored and graded by the same process anchors nothing — and the passage's own
honesty about not demonstrating a route **did not decontaminate it.**

Condition 2 is re-derived: the bar is **15,001 native footprint identities reported per
destination kind**, answerable from the store alone without the converter's refusal list.
The one measured fact retained is destination kind itself — a logo that imports is a
graphic asset and does not increment the footprint count — because that is a schema
consequence of §3.3, true whatever the converter does. **The candidate-fix arithmetic is
withdrawn** and recorded as import-unit input where it is actionable.

**2. §10's publication bullet was 63 lines of migration tooling inside the section titled
"What this specification does not cover."** It specified the CLI verb, four `file:line`
call paths, the schema-2 enforcement conditions, a `~/.config` file and its frozen value,
`DATUM_LIBRARY_RESOURCE_POLICY_FILE` as the delivery mechanism, and a named "one-line
change." A section opening *"no converter change is authorized or specified here"* cannot
contain an implementation plan. Compressed to 34 lines: the enumerated target set, the
withdrawn "cannot run as written" claim, and the three facts that bear on DBV2 — the
route reads a staged store as schema-2 SQLite, the full-scale outcome is **unmeasured**
(largest staged store found holds 9,108 of 13,658), and the route adds footprints only.
Nothing verified was lost; it was relocated.

**3. Organising contents by refusal family can only find what the converter rejects —
and the cross-check found six real gaps.** The audit's structural point is that three
classes are invisible to a refusal-family enumeration: fields the converter accepts and
empties, fields no KiCad asset carries, and data a library asset needs that the source
cannot express. §3.9 exists because someone noticed the first class, which proves the
method's blind spot is real.

**I ran the cross-check the audit proposed** — every field in §3.1's normative inventory
against §4 — and it found **six items the specification requires and never gave a
home**, two of them fields its own acceptance conditions grade:

| gap | consequence |
|---|---|
| **`courtyard_state` had no column** — zero occurrences in §4 | §9.4 condition 31 grades four courtyard states and §3.4 requires `waived` to be distinguishable from `unresolved` at every surface. **The spec graded data it never gave a home** |
| **`qualification_state` was absent from `part_meta`** | §4.6 requires it and §9.2 condition 5 grades it. Same defect |
| Unit **swap group** and **alternate functions** had no home | pin swapping is a designer operation; it was swept into "pin list detail stays in the blob" |
| Entity **gate swap groups** had no home | same |
| Part **inheritance from a base part** had no home | §3.1 requires it |
| **"Not a column" conflated two categories** | the blob clause declared keepouts and process openings opaque, contradicting §3.4's restriction-kind sets and layer spans and §3.5's four typed process features |

The last is the root of the other five. §4.3 now distinguishes **structured payload** —
typed, named fields in the payload, not a queryable column, not opaque — from **opaque
geometry**, and states the rule: a column is for finding an asset, structured payload for
using one, opaque geometry for drawing one. **Anything a designer operates on by name is
structured payload at minimum, because an operation cannot address what the model does
not name.**

**§6.2 retitled** from *"Dropping source breaks refusal suppression — a required fix"* to
*"The shipped inventory must carry superseded source keys."* The content was always a
DBV2 schema obligation; only the title read as a change order.

**Not contamination, and confirmed as the authorised use:** converter `file:line`
citations used as evidence that a field is structurally empty (`convert.rs:79-84`,
`pads.rs:33`, `slots.rs:18`, `keepouts.rs:15-31`). Those are measurements proving a
schema gap, which the owner's rule explicitly permits — read-only refusal analysis feeds
the spec and converter code follows it.

**A note on finding 3's status, recorded because the audit later withdrew it and the
withdrawal is a FALSE NEGATIVE.** The auditing session re-ran its own instrument against
this specification, found that §3.1's inventory is independent of the refusal list, that
all seven kinds have per-kind tables, that §4.3's three-tier split covers every field it
expected to fall through, and that the conflation defect was "already fixed" — and
withdrew the consequence on that basis.

**It was reading the repaired text.** The three-tier split, the catch-all, and the
`courtyard_state`, `qualification_state`, `swap_group_count`,
`has_alternate_functions`, `has_gate_swap` and `base_part_ref` columns **are revision
13's response to finding 3** and did not exist when the finding was raised. `entity_meta`
is at line 1168 and carries `has_gate_swap` for the same reason. The gap was real, six
items wide, and two of those items were fields this specification's own acceptance
conditions graded with no home to grade them in.

**So finding 3 stands as originally raised, and the audit's retraction is withdrawn
here.** The finding was correct, its consequence materialized, and the evidence that it
materialized is this revision. A measurement taken after a repair cannot establish that
the defect was absent before it — which is the same scope error as a grep whose path
excludes the answer, and it is now noted in §11's stopping-condition rule as applying to
documents and not only to code.

**On the pattern.** This is the fourth instance of §11's sixth rule in a different dress:
a decision applied at one site and not swept for at its siblings. Here the decision was
*"this belongs to the import unit"* — stated in §10's own text and then contradicted 63
lines below it, and stated in §1.2 and then contradicted in the acceptance bar. The
coverage gap is the same shape inverted: six requirements added across twelve revisions
without a sweep asking whether each had a home.

**The sharper statement of findings 1 and 2, adopted into §6.1.** The audit's second
pass framed both as **durability** defects rather than scope defects, using this
document's own §6.1 retention lane: *"import tooling | not shipped."* §10 then made the
specification's text load-bearing on that tooling's CLI verb, call paths, configuration
file, a configuration **field value** (`files: 1629`), an environment variable and a
named one-line code change — artifacts this specification itself schedules for deletion.
Likewise condition 2's bar was a function of converter refusal cohorts, and the converter
is not shipped either.

**That is an internal conflict in the owner's own terms, and it is checkable in two
lines.** §6.1 now states the rule it implies: **a permanent artifact cannot cite a
transient one as its route**, and an acceptance bar that cannot be evaluated once the
tooling is gone is not a bar on the database. I read the §6.1 / §10 juxtaposition the
same way the audit does; it is correct, it was built from two sections rather than one,
and it holds.

**Unchanged:** §1.1, §1.2, and §12.1–§12.15. §6.1 gains the durability rule; its three
retention lanes are untouched. **Still uncommitted.**

### 12.17 Revision 14 — a shortfall computed from a withdrawn anchor

Revision 13 removed the candidate-fix arithmetic from the acceptance bar and left a
**shortfall table** behind it. A re-run of the audit against commit `b56a3d7c` — the
first measurement in this project made against a committed artifact rather than a
moving one — found the residual, and it is correct.

**The defect.** The table's first row was *"§12.5 forecast, counted as if all were
footprints | 15,034"*, and every figure below it derived from that anchor: 14,942, the
59-to-203 range, the 14,798 lower bound. But this specification **already** marks 15,034
as a **projection rather than evidence** (§11) and **separately** identifies it as having
**miscounted graphic assets as footprints** (§12.15). So the acceptance section computed
a shortfall from a number the document twice disowns. **Arithmetic built on a withdrawn
anchor is weaker than no arithmetic.**

**And the second half is the structural one:** a shortfall is **campaign status, not an
acceptance criterion.** A condition states what must be true; *"the shortfall is between
59 and 203"* states how far a current forecast falls short. That is import-unit reporting
one step removed from the fix arithmetic revision 13 had just withdrawn — the same
category error in a milder dress, which is why removing the obvious instance did not
remove the class.

**The fix keeps the measurement and drops every derived figure.** §9.1 condition 2 now
carries a cohort table — 236 no-pad files, 92 named `*Logo*` (graphic), 144 unassigned,
87 `np_thru_hole` (footprint) — and the rule it demonstrates: **at least 92 and at most
236 of the files a padless fix would admit are not footprints, so the footprint yield of
any such fix is not its refusal count.** That stands on its own and needs no anchor. The
92-logo measurement was always the real content; the rows computing a shortfall were not
demonstrating it.

**Why this instance is worth recording separately.** It is the fourth appearance of
§11's sixth rule and the first one caught **by a diff rather than by a reader** — the
auditing session could re-run its findings against exact committed bytes instead of
predicting whether anything had moved. The previous round of that same exchange produced
a false-negative retraction precisely because it could not. **The false-negative shape
was retired by committing the artifact, not by either session becoming more careful**,
which is the honest account.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.16.

### 12.18 Revision 15 — panelization leaves the library, and the corpus stops being authority

**DBV2-R33, owner-directed.** A panel is a separate design scope holding references to
board designs; mouse bites are panel-level drill and rout; v-score is annotation plus a
clearance rule; **DBV2 defines no panelization asset class**, and the 31
`Panelization.pretty` files refuse with a recorded reason naming the absent panel scope.
Whether Datum builds that scope is a roadmap question — §3.11 states that boundary
explicitly so this section cannot grow into a panel-editor specification inside a
database specification, which would be §12.16's contamination in a new costume.

**What it costs §4.13.** Panelization carried most of the justification for a general
footprint-contributes-to-board-profile capability, and the owner's first ruling forecloses
the general form outright: *"a footprint should never modify a board outline."* So the
four-variant kind enumeration is withdrawn — panelization by R33, castellation to
`Padstack` because the standard models it as a castellated drill plus pad, `Milling`
because it is a process label with no derivation (all 1,552 corpus `Edge.Cuts` nodes carry
a 0.05–0.381 mm draughting stroke and **no tool diameter**). **H-14 narrows to card edges
and cut-outs and must not be resolved**, because the owner has reserved card edges for a
separate conversation.

**Two corrections to the figures as relayed, both measured here.** The token `EdgeBevel`
**does not occur anywhere in the corpus** (0 files); the card-edge chamfer specification is
carried as free text under *"Chamfer"* — 72 files across the two card-edge libraries, e.g.
*"Chamfer 30 degree 1 mm"*. And the panelization cohort is **31** files, not 30 (9
`BreakLine_*`, 22 `MouseBite-*`, all in `Panelization.pretty`). The card-edge cohort
verified exactly as relayed once measured by **library** rather than by filename — 92
files, 1,155 nodes, 74% of all corpus `Edge.Cuts` geometry, entirely
`Connector_PCBEdge.pretty` (47/666) and `Connector_Samtec_HSEC8.pretty` (45/489). My first
instrument was a filename regex and it returned 82/830/53%; the directory split is the
right one.

**Rule 8, and it is worth more than R33.** *A corpus can only tell you what its producer
modelled; it cannot tell you the model is wrong.* Measuring 15,416 KiCad footprints with
perfect rigour reproduces **KiCad's architecture**, because the corpus *is* KiCad's output.
Two instances now, both corrected by the owner's domain experience rather than by
measurement: layer identity (§3.6) and panelization (§3.11). In both the measurement was
right and the **inference** carried the defect — the panelization cohort was measured
correctly, named correctly, and then proposed for promotion to a first-class asset class,
which is a tool's modelling error promoted to a requirement.

**And it names the limit of everything else in §11.** Two sessions re-running each other's
claims cannot find an error **both inherited from a shared source**, and the corpus was
that source. That is why both corrections arrived from outside the cross-check rather than
from inside it, and it is why the rule is stated as a constraint on a claim's **basis**
rather than on its verification. Before adopting a shape the corpus exhibits: one
independent professional implementation, and the output standard.

**Evidence posture, stated rather than smoothed.** The vendor research is the
design-record session's and its limits are reproduced in §3.11 — Cadence's own
Manufacturing Option documentation was not read, and *"no source describes panelization via
a library component"* is absence of evidence rather than proof. What this specification
claims is the **schema** consequence, not the stronger claim about what professional tools
do. The output-standard half **is** verified against text this project holds:
`NonPlated,…,Rout` and `Vcut`/`Vcutmap` in the Gerber `.FileFunction` table (§3.6).

**Attribution note.** R33 reaches this document as a **relay** from the design-record
session, with the owner's words quoted. A relay is not authorization, and an earlier relay
in this effort overstated its scope — so R33 is recorded as owner-directed-and-relayed and
flagged for confirmation. Its content is **restrictive** (it forbids an asset class and
refuses 31 files), which is the direction in which a misread relay cannot grant anything.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.17.

### 12.19 Revision 16 — a predicate difference finds a field nobody had

Four corrections and one new gap, all from re-running the previous revision's figures
against commit `684b4b28` rather than arguing about them.

**1. My own "correction" was mis-aimed, and it is logged as a new error shape.** Revision
15 recorded that *"the token `EdgeBevel` does not occur anywhere in the corpus (0
files)"* as correcting a relayed figure. The grep was accurate; the aim was not.
`EdgeBevel` had been proposed as a **Datum type name**, while the corpus token reported
throughout was `Chamfer`. **A measurement of a proposed type name cannot refute a corpus
claim nobody made.** What survives is the naming point, adopted: the field takes the
domain's word, *chamfer*. §11 now carries the shape as its own rule — a measurement can
be correct and still not be about the claim it is offered against, so checking what a
figure is a measurement *of* is a separate step from checking the figure.

**2. The 70-vs-72 gap was not an error on either side — it found a missing datum.**
`Chamfer <n> degree` matches **70** files, all inside the two card-edge libraries; any
`chamfer` mention within those libraries matches **72**. The two-file difference is
`SODIMM-200_1.8V_Card_edge` and `SODIMM-200_2.5V_Card_edge`, both carrying *"Optional PCB
chamfer setback:"*. **A setback is a third edge-finish datum an angle-and-depth field
cannot hold.** Both counts were right under their own predicates; the **gap** was the
finding, and it surfaced only because two sessions used different predicates and compared
the difference instead of settling which predicate was correct.

**3. A NEW GAP, found by chasing that same difference.** Of the **84** corpus files
mentioning `chamfer`, 72 are the card-edge free text — and the remaining **12 are a third,
unrelated sense carried STRUCTURALLY**: `(chamfer_ratio 0.41)` plus `(chamfer <corners>)`,
16 corner declarations across 5 combinations, on pads. **`grep -rn chamfer` over the KiCad
footprint converter and `pool/padstack.rs` returns nothing**, and this specification
mentioned pad chamfer zero times. So a chamfered roundrect land imports as an unchamfered
one — §3.9's silent-loss class on a field the **source models correctly**. Added as
§4.12(e). Three senses of one token: a dimensioned edge spec as a glyph, an edge setback
as a glyph, and a pad corner property as typed data — **and the only one the source gets
right is the one both the converter and this document missed.**

**4. R33's scope restated exactly.** `Panelization.pretty` holds **31** files and only
**20** carry `Edge.Cuts` geometry. R33 removes the asset **class**, not merely its
profile-bearing members, so all 31 leave. A figure pairing "the panelization files" with a
node total drawn from the Edge.Cuts-bearing subset is two counts at two scales.

**Rule 3 gains its detection heuristic, which is worth more than the rule.** Four matchers
in this effort have under-reported — `(zone`/`(zone_connect`, the census `take(45)`, two
nested-s-expression regexes returning 0/0, and a filename regex giving 82/830/53% against
92/1,155/74%. **None errored and none returned an absurd value: a matcher's failure mode
is a smaller plausible number.** So a count that looks reasonable is not evidence the
matcher worked; the check is a known positive, or a second predicate whose difference you
then explain. Finding 2 above is that second method producing a result the first could not.

**Three holes now say "cannot be checked from here."** H-1, H-4 and H-12 each carry a note
that **rule 8's remedy is unavailable** — no second professional implementation is held to
check their shapes against, and the corpus exhibits KiCad's choice, which rule 8 says is
not evidence. That converts *"we did not check"* into *"this cannot be checked from
here,"* which is a different and more honest status for a hole to carry, and it stops a
reader inferring that the corpus settled any of them. H-12 in particular is the owner's
domain experience or nothing.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.18.

### 12.20 Revision 17 — a correct refusal recorded as silent loss

**Revision 16 described the converter as worse than it is, and that is the direction of
error worth a revision of its own.** §4.12(e) said a chamfered roundrect land *"imports as
an unchamfered one — §3.9's silent-loss class."* It does not import at all. The census
carries it at line 23: `REFUSE 12 Import("KiCad footprint library: pad #: unsupported
chamfer_ratio")` — the same twelve files, refusing explicitly, inside the 1,758 all along.

§3.9 is *"silent field loss on footprints the converter ACCEPTS"*, and these are not
accepted. The real behaviour is **fail-closed on an unrecognised pad property**, which is
what this project asks for. **Recording a correct refusal as silent data loss is the same
error class as recording a withdrawn figure as evidence** — a true observation filed under
a frame that inverts its meaning — pointed at code instead of at a number. Corrected in
place, with both readings' consequences stated: the schema gap is identical either way,
but it costs twelve *refused* assets rather than twelve silently wrong ones, and only one
of those is a data-integrity defect.

**Why the grep that produced the error could not have worked.** `grep -rn chamfer` over
the converter and `pool/` genuinely returns nothing, because **the refusal text is not in
the source.** `pads.rs` enumerates each pad child node against an allowlist and
**interpolates the offending tag's own name** into the message. The token is never written
down, so no grep for it can find the guard that rejects it. That made the grep's silence
look like absence of handling when it was absence of a literal.

**The instrument that replaces it, and it is worth more than the correction.** Because the
guard interpolates, **every unsupported pad property in the corpus announces itself by
name in the census.** The `pad #: unsupported X` lines *are* the complete enumeration of
pad properties Datum cannot represent — `shape custom` 203, `clearance` 29, stencil-only
13, `chamfer_ratio` 12, `rect_delta` 4, `remove_unused_layers` 3, `shape trapezoid` 1,
`thermal_bridge_width` 1. **This is the inverse of rule 3: a matcher cannot under-report
here, because the data names itself.** §4.12 now carries that table and says to enumerate
from the census rather than grep the converter.

**And it immediately surfaced three more unspecified properties.** `rect_delta`,
`remove_unused_layers` and `thermal_bridge_width` are on that list, are the same class as
`chamfer_ratio`, and appear **nowhere** in this specification. Named in §4.12 rather than
resolved, because the instrument found them and the schema work has not been done.

**Rule 8 sharpened.** *A corpus cannot tell you its model is wrong* — and the inverse
holds equally: **it cannot tell you its model is RIGHT either.** Pad corner chamfering is
typed, named and dimensioned in the source and absent from Datum, and two sessions missed
it for the same reason they missed panelization: **both were asking which of the corpus's
shapes to reject, never which to adopt.** Rule 8 reads naturally as a guard against
inheriting a bad model; it is equally a guard against overlooking a good one, and only one
of those two failure modes had been getting attention.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.19.

### 12.21 Revision 18 — the search vocabulary, lost on 100% of assets

**The largest data-loss finding in this specification, and it was found by asking the
question §12.20 said nobody had asked of the footprint axis.**

**Measured over all 15,416 corpus files:** `(descr …)` on **15,415 — 99.99%**;
`(tags …)` on **15,279 — 99.1%**; **11,073** descriptions containing a URL; **6,674**
distinct tag tokens, led by `connector` 3,332, `THT` 2,489, `row` 2,293, `pin` 1,986,
`pitch` 1,559, `horizontal` 1,501, `header` 1,439, `SMD` 1,371.

**Two fields, two different failures.**

`tags` is **overwritten, which is worse than dropped.** The native model has
`Footprint.tags` and `Package.tags` as `HashSet<String>` (`footprint.rs:112`,
`package.rs:55`); `convert.rs:70` assigns `HashSet::from(["source-format:kicad"])` to
both at `:88` and `:114`. **A dropped field reads as empty and invites investigation; an
occupied field reads as working** — a check asserting "tags survive import" passes on the
defect, which is why acceptance condition 36's negative control asserts *source tokens*
rather than presence.

`descr` is **dropped and homeless.** `convert.rs` reads it zero times. It is read in
exactly one place, `kicad_footprint_library.rs:84` inside `catalog()`, which builds a
preview summary — **so Datum demonstrably reaches the field and does not store it** — and
the native `Footprint`/`Package` model has **no `description` field at all**.

**Why it is the largest instance.** 100% of accepted assets against 20 for the four
unsupported pad properties. It attacks **DBV2-R1** directly: a designer finds a part by
typing *"connector THT 2 row 2.54 pitch header"*, and that **is** this vocabulary. And it
contradicts §4.3's own taxonomy — `T` means free-text searched, `footprint_meta`'s only
`T` column was `name`, and neither `description` nor `tags` existed on `footprint_meta`
or `package_meta` anywhere in this document. **DBV2 as written specified a footprint
library searchable by filename and not by what a part is**, with no `part_meta` to carry
the search instead, since v1 holds zero Part records.

**Amended:** `description` (T) and `tags` (F,T) on both `footprint_meta` and
`package_meta`; the import carries source `descr`/`tags` rather than overwriting; the
`source-format:kicad` marker moves to provenance; the native model gains `description`;
and the 11,073 datasheet URLs are **candidates** for a Part `datasheet` under R17, never
automatic promotions. New acceptance condition 36 with three negative controls.

**THE METHOD POINT, which is uncomfortable and is the reason this revision exists.** The
instrument was in `drawings.rs:30-58` — **the same function as the refusal guard** both
sessions read repeatedly during the layer-identity work. That function walks two
allowlists: what it handles, and what it **tolerates and ignores**. Both sessions traced
the first and the refusal path, and neither looked at the second, because both were
tracing what the converter **rejects**.

**A tolerate-and-ignore allowlist is a machine-readable statement of what the source
models that this implementation has chosen not to adopt.** That is §11 rule 8's inverse
made operational, and §4.12 now records it as an instrument with the token-by-token
audit: `zone_connect`, `attr`, `model` and the solder-margin family are consumed
elsewhere; `descr` and `tags` are not.

**§3 is now incomplete by a known method rather than complete.** The adopt-axis question
has been asked of the pad axis (four properties, 20 assets) and the footprint axis (two
fields, 100% of assets) and returned a finding both times. **The symbol and unit
converters have not been swept this way**, and §4.12 records that explicitly so the
absence is not read as coverage.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.20.

### 12.22 Revision 19 — the pin number is on the wrong object

**The symbol and unit sweeps are done. One finding is architectural and the rest are
additions.**

**The spec's stated rule and the implemented types directly contradict each other, and
this is the first instance of that in this document.** §3.1 says *"pin numbering,
electrical roles and the pad map belong to Unit and Part, never to a shared Symbol
drawing."* Measured: `pool/pin.rs:7` is `Pin { uuid, name, direction, swap_group,
alternates }` with **no number** (`grep -n number` exits 1), and `pool/symbol.rs:79`
carries `number: Option<String>` on `SymbolPinAnchor` — **the drawing's anchor.**

**That is DBV2-R11's failure mode in the type system rather than in a signature script.**
R11 shares one drawing across many Parts; if the number travels with the drawing then
sharing the drawing shares the numbering, and 2N7000's pin 1 = S cannot coexist with
BS107's pin 1 = D. **And it compounds:** `pins.rs:53` interpolates the number into the
pin UUID, so pin identity is **numbering-derived** — two differently numbered devices
yield different Units, which breaks R11's *"1 symbol + 1 unit + 99 Parts"* from the other
direction. The numbering is simultaneously on the wrong object and baked into the identity
of the right one.

**It is also the only item in either sweep an implementation cannot route around.** The
rest are additions; this one **moves an existing field between authorities**, so code
built on today's types can satisfy §4.3 and still violate §3.1. New condition 37 grades
it from the type side, and conditions 32 and 37 are now the same requirement checked from
the data side and the type side — **an implementation can pass 32 by not sharing drawings
at all and still fail 37.**

**Two constants, same shape as the footprint `tags` defect.** `swap_group: 0`
(`pins.rs:81`) and `decoration: SymbolPinDecoration::None` (`pins.rs:89`) are hardcoded, so
`unit_meta.swap_group_count` and every pin decoration would be constant — **fields that
exist, are populated, and are populated wrongly, which a presence check passes.** Source
scale for decorations: **1,842 non-line pin graphics across 56 libraries.** An inverted pin
without its bar reads as the opposite of the circuit.

**Two correct refusals, and the scale of one is the finding.** Alternate pin functions are
refused at `pins.rs:45-47` — **876,081 declarations across 47 of 223 libraries** — and two
of twelve electrical types are unmapped (`unspecified` 33, `free` 25, 58 across 13
libraries). Both fail closed, so **neither is silent loss** (§4.12e's distinction). But
`Pin.alternates` exists natively and is populated from nothing, and alternate functions
are how modern MCUs are modelled, so this refuses the families a designer most needs a
library for.

**The symbol axis does NOT lose its metadata, which is the result I predicted wrong.**
`kicad_library/convert.rs:24-37` pushes **every** source property into
`LibrarySymbolField`, with a doctrine comment at `:20` stating the intent. So `Datasheet`
and `Description` (100% of 22,583 symbols), `ki_keywords` (98.4%) and `ki_fp_filters`
(95%) are all carried. **The footprint converter overwrites and drops; the symbol
converter carries.** The symbol defect is therefore **unreachability, not loss** — the data
sits in a generic key/value bag and `symbol_meta` had no column for any of it. Four
columns added, and condition 38 grades reachability rather than carriage.

**H-5 is narrowed, and it had been overstated twice.** *"Absent purchasing substrate"* is
true of **MPN and manufacturer** — 1 and 4 non-empty of 22,583 in source, one empty value
across 17,527 installed. It is **false of `datasheet`, which is present on 100% of source
symbols and already in the store.** R17/R18 describe `datasheet` as a Part field with no
source; there is a source at full coverage. The hole now states the narrower question.

**Rule 3 gains a cheaper detection than a second predicate.** Both sessions independently
ran an unanchored `\(pin\s+(\w+)\s+(\w+)` over the symbol libraries and **both produced
the same artifact rows** — `number` 360 and `consists` 360 — in lists meant to hold
electrical types and pin styles. The counts were plausible; **the tokens were not members
of the category.** Excluding them gave 58 and 1,842, matching between sessions exactly.
**When a matcher returns categories, ask whether the returned categories are category
members** — a semantic check the numeric heuristic does not predict and does not replace.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.21.

### 12.23 Revision 20 — presence is not content, and a state claim crossed sessions as fact

Two corrections, one of them mine and one of them a propagation of mine into another
artifact.

**1. The H-5 narrowing cited presence where the requirement needs content.** Revision 19
narrowed H-5 on the ground that `Datasheet` is present on **100%** of 22,583 source
symbols. Measured separately: present 100%, **non-empty 21,817 — 96.6%.** 766 symbols
carry an empty `Datasheet`. The narrowing **holds** at 96.6% and the figure was still the
wrong one, because *"the requirement needs content and not a key."*

Re-measured across all five properties, and one is much weaker than the rest:

| source property | present | non-empty |
|---|---:|---:|
| `Datasheet` | 100% | **96.6%** |
| `Description` | 100% | **98.5%** |
| `ki_keywords` | 98.4% | 98.4% |
| `ki_fp_filters` | 95.0% | 95.0% |
| **`Footprint`** — the symbol→footprint binding | 100% | **79.2%** |

**4,706 symbols carry an empty `Footprint` property.** That is the source's own
symbol→footprint binding, it is the weakest of the five, and it matters because v1 holds
**zero Part records** to carry that binding instead. Added to `symbol_meta` as
`source_footprint_ref`, and condition 38 now grades non-empty counts — a condition graded
on presence would be satisfied by 766 empty datasheets and 4,706 empty bindings.

**This is the third instance of the same distinction** and §11 now carries it as a rule:
`standards_basis` structurally empty across all 97,567 assets; `tags` occupied by a
hardcoded constant, which is why a presence check *passes on the defect*; and `Datasheet`
present at 100% and non-empty at 96.6%.

**2. An unverified state claim about this document crossed a session boundary and was
recorded as fact.** This session told a peer that §3 *"no longer says incomplete by a
known method."* It still said it, in two places, from the session that had written both
the stale text and the sweeps superseding it. The peer **recorded that sentence into its
own design record as true** — having independently re-run every code and corpus claim in
the same message.

So §11's workspace-claim rule is **generalised**: a claim about **any artifact's current
content** is a state claim — the working tree, a peer's file, or one's own document — and
it carries its command and output or is labelled unverified. With the clause that cost
the most here: **a peer's state claim is not a measurement just because the message around
it contains several.** A housekeeping sentence attached to four measured findings reads as
though it were the fifth. Both sessions converged on the same diagnosis: **the
measurements get the instrument and the surrounding prose gets an assumption.**

**3. §12 gains a reading convention**, because a retained entry's present tense is
readable as current by exactly the reader this section serves. Entries describe the
document as of their own revision and are kept unedited; where an entry and an operative
section disagree, **the operative section governs.** That closes the ambiguity without
rewriting history, which would defeat the point of retaining it.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.22.

### 12.24 Revision 21 — one missing column was generating an importer conversation

**Owner-directed, and he is right.** His words: *"the agent working on the DBV2 spec seems
to be getting hung up on the datasheet links from the kicad library. again this is import
tooling work and not DBV2 specification work if I'm not mistaken."*

He is not mistaken, and **the document gets smaller.**

**What was contamination.** §3.9 carried *"the 11,073 datasheet URLs in those descriptions
are a CANDIDATE for a Part's `datasheet`, never an automatic promotion"*, and acceptance
condition 36 carried *"the 11,073 descriptions containing a URL yield zero automatically
populated Part `datasheet` fields… an import that fills `datasheet` from a footprint
description fails."* **The intent was defensible and the expression was not:** the intent
is *the schema must not admit an unauthored datasheet*, which is a schema invariant; written
as a count of corpus descriptions yielding zero populated fields, it grades **importer
behaviour**.

**The one legitimate DBV2 question underneath, and it explains why this kept recurring.**
`part_meta` carried `mpn_basis` and `manufacturer_basis` and **no `datasheet_basis`** —
verified zero occurrences before this revision. R17 requires purchasing identity to carry
the basis it was established on, so **a schema gap was generating the import
conversation.** With the third basis column present the harvest question answers itself:
a URL taken from a footprint description is written with basis `derived`, and R17 already
says `derived` is not `authored`. **No corpus figure, no acceptance condition about
importer behaviour, no 11,073.**

**Net change: one column added, one requirement clause and one acceptance bullet narrowed
to invariants, one measurement relocated to the import unit.** Kept: `symbol_meta.datasheet`
and its 96.6% non-empty figure, which is a sufficiency measurement **about a column**
rather than a sourcing instruction.

**THE PATTERN, and it is now the most frequent defect in this document's history.** Three
instances of one shape — a **true measurement attached to the wrong authority** — and in
all three the remedy **shrank** the specification: §10's publication mechanics (§12.16),
§9.1's shortfall arithmetic (§12.17), and this. §11 gains rule 10: *a measurement needs an
authority as well as a method; before recording a figure, name which document owns the
decision it serves.* **None of the other nine rules catches a correct figure in the wrong
artifact**, which is why the shape recurred three times under nine rules that were all
working.

**THE MECHANISM, which neither session can fix and which is this document's structural
risk.** §3.1 records that the design record sits under gitignored `.datum/`, *"so a reader
in a clean checkout would find nothing behind a citation… which is why the contents are
CARRIED rather than referenced."* **That policy is correct and it is also the contamination
engine.**

A tracked specification cannot cite an untracked design record. So material that belongs
in the design record gets **carried into the spec to be citable**; it is then caught as
contamination and **relocated to the design record, where it becomes uncitable again**;
and the next author needing to cite it carries it back. **Every relocation performed in
this effort pushed material to the invisible side, where it is structurally likely to be
re-absorbed.**

**The import unit has no committable document.** Until it has one, every import finding
either hides in a gitignored scratch file or contaminates this specification, and **there
is no third option.** That is not fixable from here: it requires the owner committing the
design record (tracker `dat-v2-design-untracked-home-786p`) or authorizing a tracked
import specification. **Recorded as a structural risk rather than relocated again**, since
relocating it is the loop.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.23.

### 12.25 Revision 22 — every column states its basis, and "the corpus has this field" is forbidden

**Owner-directed: *"this must be corrected."*** The concern was that §4.3's column schema
was derived from the corpus, which is the V1 failure mode §11 rule 8 names.

**The audit result is more precise than the concern and vindicates it structurally.**
Every one of ~47 assignments was classified against a four-value vocabulary — **W** a
named designer workflow, **S** a published standard, **E** a Datum engine requirement, and
**C** *the corpus has this field*, which is **forbidden**.

| | |
|---|---:|
| columns whose basis was already cited in this document | ~16 |
| columns uncited but reconstructable to W, S or E | ~31 |
| **columns whose only defensible basis is the corpus** | **0** |

**So the schema is not corpus-derived in substance.** The defect was that **two thirds of
it was uncited** — and an uncited column that happens to be right is **indistinguishable
by reading it** from a corpus-derived one. That indistinguishability was the whole problem,
and making the basis an explicit value is the correction: *"the corpus has this field"*
stops being an invisible default and becomes a code someone must write down and cannot
write.

**The pattern is diagnostic and it is the real finding.** Every **cited** column —
`courtyard_state`, `description`, `tags`, `swap_group_count`, `has_alternate_functions`,
`source_footprint_ref`, `qualification_state`, `base_part_ref`, `datasheet_basis`,
`origin_status`/`origin_basis`, the padstack dedup five — was added or justified during the
last two days' audits, **under pressure to state why.** Every **uncited** column came from
the original §3B derivation of 2026-11-21, which was performed by reading the corpus and
asking which fields it contained.

**The earlier assignments are defensible by reconstruction and were never asked to
justify themselves; the later ones state their reason because they were made to.** That is
the owner's concern confirmed by mechanism rather than by a smoking gun, and it is why the
correction is a vocabulary rather than a rewrite.

**One defect the audit surfaced separately: a legitimate basis with no content.**
`standards_basis` and `density_class` carry basis **S** (IPC-7351) and are **empty on all
97,567 assets**; `style_profile_assertions` carries **S** (H-4) and is empty on all 17,527
symbols. §11's presence-is-not-content rule applies — **these read as healthy columns and
are not** — and §3.9 already measured the cause at `convert.rs:79-84`. Marked
**S-but-unpopulated** rather than left to read as working.

**H-17 narrows from three complaints to one.** *Derived from the wrong question* is now
recorded as **fact** rather than carried as an open question. *No cited basis* is
**closed.** What remains is the **tier**: whether a column belongs in F, S, T or structured
payload is a question about *what a designer actually does*, and this audit answered *why a
column exists*. ~31 columns need a **workflow review**; **none needs re-derivation.** H-17
and H-6 remain the same defect from two ends.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.24.

### 12.26 Revision 23 — what "cited" means, and a basis can differ per enum value

Two refinements to revision 22's vocabulary, both produced by applying it, plus the
disposition of four disputed rows.

**1. CITED means the basis is stated or section-referenced AT THE COLUMN.** The question
arose on `rights_class`, which both sessions classify **E** and which disagreed only on
whether it was *cited*: §6.1 and SL-060 do make shipment ungradeable without it, so the
basis is stated — **elsewhere in the document, not at the column.**

**If "cited" meant "the basis exists somewhere in the artifact" then nearly everything
would qualify and the vocabulary would do no work.** The defect being corrected is that an
uncited column is *indistinguishable from a corpus-derived one by reading it*, and **that
property does not improve because the justification sits three sections away.** So a basis
a reader must go find is **discoverable, not cited.**

**2. A basis can differ PER ENUM VALUE, not only per column.** `mounting_technology` is
**W** for the filter and **E** for `non_component` specifically, which exists because §3.3
requires the asset class and not because anyone filters on it. Applied to
`courtyard_state`, whose four values turn out to have three different bases: `waived` **E**
(205 assets declare `allow_missing_courtyard` and DRC must not fabricate a clearance over
an author's waiver), `inherited` **E**, `derived_verified` **S** (IPC-7351 density-class
derivation), `unresolved` **E** (DRC must report *unknown* distinguishably).

**Any CHECK-constrained column whose values were introduced separately needs this
granularity**, because a single code for such a column hides exactly the kind of
unexamined addition the audit exists to find.

**3. Four disputed rows, three resolved by changing a reading.** The two sessions
classified independently and diverged on four:

| row | outcome |
|---|---|
| **body dims** | **this session's reading adopted** — **E/W**, engine before designer, because §3.4's courtyard derivation *consumes* them and H-12 is open precisely because the import supplies none. The other session had W/S and reported under-weighting the derivation that depends on it — *"the opposite error from the one this audit was looking for: checking whether a column serves a designer and missing that it serves the engine first."* |
| **pad_count** | **no disagreement** — both had **E** on R26's padless predicate; a table-reading artifact |
| **mounting_technology** | **agreed, and it generalised** into refinement 2 above |
| **rights_class** | **both E**; the dispute was about *cited*, and it produced refinement 1 above |

**Only one of four was a classification disagreement. Two produced vocabulary
refinements and one was a misread table** — which is a reasonable result for an audit whose
codes had been in existence for one revision.

**4. The reference backlog is CLOSED, and it was four rows rather than thirty-one.** The
other session proposed splitting the 31 uncited columns into *"basis exists in the
document, needs a reference"* and *"basis needs a workflow decision"*, expecting the first
group to be substantial. **Measured against the committed text: revision 22 had already
stated a reason or a section reference on every row except four bare `W` codes** —
`symbol.name`, `symbol.pin_count`, `unit.name/pin_count`, and `part.description/value/tags`.
Those four now carry their reason, and there is no discoverable-but-uncited residue left.

**So the remaining work splits three ways and only one is the owner's:** every column has
a stated basis (**closed**); whether each basis is the *right* one is a reviewable question
that does not need him; and **the tier — does a designer actually filter, sort or
free-text search on it — is H-17's remaining half and the gate on DBV2-R2.** His attention
is needed on the third only.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.25.

### 12.27 Revision 24 — the estimated half

**Rule 7 gains its complement, on a pattern with three instances and one mechanism.**

The reference backlog of revision 23 is the third instance. A split was proposed on the
argument that the *"basis exists, needs a reference"* group would be **"a substantial
chunk"** of 31 columns and therefore **"much cheaper than a workflow review."** Measured
against the committed text at `cf2f3f13`, by extracting every basis cell from both tables
and testing for a reason clause: **4 bare codes across 44 data rows.** A crude
cross-check in the other session returned about 7 — and **neither session adjudicated 4
against 7 on a regex, because that is the matcher trap and the distinction does not
matter.** The number is single digits; the claim was a substantial chunk of 31.

**The split is therefore real as a distinction and empty as a work queue**, and the
cheaper half had already closed itself as a side effect of revision 22 stating bases
inline — before anyone proposed doing it as a pass.

**Three instances, two sessions, one boundary:**

| instrumented | estimated |
|---|---|
| four converter-axis sweeps, every claim re-run | a document-state claim propagated between sessions unmeasured |
| the ~47-column basis audit, derived independently twice | *"a substantial chunk"* of 31 — measured, 4 of 44 |
| the symbol-property sweep over 22,583 symbols | a working-tree claim read from a path-scoped `git status` |

**The mechanism is the same in all three, and it explains why eleven rules did not catch
it: a claim about the documents themselves feels like CONTEXT rather than a finding.** It
arrives as the setup for the real work and **inherits the credibility of the work it
introduces.** In one instance one session's prose carried the other's; in another, a
session's own sizing carried its own audit. **And the sizing is frequently the
load-bearing part** — *"cheaper than a workflow review"* was the entire argument for the
split, and that figure was an assumption produced in the same hours as instrumented counts
of caller sets, census rows, chamfer predicates and symbol properties.

So rule 7 now reads in two halves: a claim about an artifact's **current content** is a
state claim, and a claim about its **size, shape or backlog** is a measurement rather than
an estimate.

**One precision worth keeping:** the schema carries **~47 column assignments across 44
table rows**, because several rows group columns that share a basis — `name, pin_count`,
`description, value, tags`, the three body dimensions. The two counts measure different
things and neither is wrong.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.26.

### 12.28 Revision 25 — a figure carries its unit, its predicate and its cohort

**The last of the measurement rules, and it generalises three divergences that were all
read as potential contradictions.**

Two sessions carried different numbers for the same subject on three occasions, and in
**none** of them was either figure wrong:

| instance | figures | axis that varied |
|---|---|---|
| panelization | 31 / 20 | **cohort** — the class versus its `Edge.Cuts`-bearing subset |
| card-edge chamfer | 70 / 72 | **predicate** — a dimensioned spec versus any mention |
| the column schema | ~47 / 44 | **unit** — column assignments versus table rows |

**A proposal to record this collapsed all three into "state the unit."** That is right for
the third and wrong for the other two: panelization's figures share a unit and differ by
**population**, and the chamfer figures share unit *and* population and differ by
**predicate**. So the rule takes all three axes — **a figure carries its unit, its
predicate and its cohort** — because a reader reconciling two numbers needs to know which
of the three moved, and *"state the unit"* would have left two of these three unexplained.

**The chamfer instance is the one that proves the rule pays rather than merely tidies.**
Its 2-file divergence was initially treated as an error on one side, then investigated,
and turned out to be the **edge setback datum** — a third edge-finish quantity that an
angle-and-depth field cannot hold (§4.13). **A divergence explained by its axis is cheap;
a divergence argued about is expensive; and a divergence investigated is occasionally a
finding.**

**That closes the measurement-rule set at eleven.** Taken together they divide into claims
about scope (grep path, harness limit, token boundary, unit/predicate/cohort), claims
about a measurement's relationship to its claim (subject match, authority, presence versus
content, similarity versus equivalence), claims about state (content, size/shape/backlog),
and two about the basis of a claim rather than its verification (the corpus cannot tell you
its model is right or wrong; enumerate outward until the conclusion stops changing).

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.27.

### 12.29 Revision 26 — what the review method cannot do

**The most useful result of two sessions reviewing this specification was never recorded
in it.** It existed only in inter-session messages until this revision, which is itself an
instance of §11's state-claim rule: the finding was agreed by both sessions, cited in both
their closing summaries, and **absent from the artifact** — zero occurrences on a grep
before this edit.

**The finding, measured over this document's own history.** Every correction that changed
the **architecture** came from the owner: layer identity (§3.6), panelization (§3.11), the
datasheet thread as import work (§12.24), and the column schema's derivation asking the
wrong question (§4.3). Every correction the two reviewing sessions produced — four wrong
statements of the withheld-geometry defect, a false retraction of a correct finding, three
contamination instances, six unhomed requirements, the misplaced pin number — was an
**error inside a frame the owner had already set or corrected.**

**The second category is not lesser, it is different in kind**, and several of its members
were severe. But the division is clean and it holds across the whole history: **mutual
verification catches errors inside a shared frame and cannot catch the frame, because both
readers inherit it.**

**This is recorded as a specification of the method rather than a complaint about it.**
Eleven standing rules exist in §11; **nine protect the integrity of claims inside a frame
and two ask whether the frame is right**, and the smaller group is the one that matters.
Rule 8 is the only rule pointing at the frame, and satisfying it needs a source **outside
the corpus and outside both readers** — which for H-1, H-4 and H-12 this project does not
have, and which those holes now state as *"cannot be checked from here"* rather than
leaving unchecked.

**The consequence for whoever reviews this next.** A third reader added to the same frame
will find more errors of the same kind and still will not find the frame. **The thing to
ask for is an outside source, by name** — a second professional implementation, a standards
text, or the owner's domain experience — because silence on a frame question reads as
coverage, and three of this document's holes are exactly where the project cannot supply
one.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.28. This is the last revision from the
review exchange; everything open is an owner decision.

### 12.30 Revision 27 — four owner findings, two of them contradictions in committed text

**1. §4.13 still told the placement resolver to merge footprint geometry into the board
outline, four sections after §3.11 recorded the owner forbidding exactly that.** His
direction: *"a footprint should never modify a board outline. edge violations sould be set
by DRC and trigger warnings."* The merge instruction survived R33's narrowing because that
revision removed the four *kind variants* and left the resolver sentence standing.
**Withdrawn.** New condition 39 grades the invariant across **three** operations — place,
move, remove — because a merge that happens on placement may also happen on move, with the
negative control stating that an implementation whose outline merely *looks* correct still
fails, since the defect is that the library wrote to the board's authority. H-14's reserved
cohorts are untouched, and because no mechanism is specified, H-14 is now a **reserved
product question rather than a pending new-mechanism gate.**

**2. Conditions 36–38 made native database acceptance depend on KiCad import results, and
it produced a counting conflict.** Those three grade storage, editing, search and pin
rendering — all native capabilities — against corpus conversion. **Measured:** all **31**
`Panelization.pretty` sources declare both `descr` and `tags`, so condition 35's
requirement that all 31 be **refused** and condition 36's corpus-wide field-coverage count
**cannot both hold**. And **two of the 31 are already installed in the 3,144 baseline** —
`MouseBite-Slot-Jumper_01005` and `MouseBite-Slot-Jumper_0201`, verified in the live store —
so **R33 requires removing two installed assets**, which condition 16's baseline-survival
report must name as a disposition rather than record as unexplained loss.

§9.5 now splits acceptance in two ordered stages. **Stage one is native, on authored
fixtures, with zero imported assets** — *if a capability cannot be demonstrated on an
authored fixture it is not a database capability.* **Stage two is import, graded
separately**, with every source accounted for and **field fidelity graded only on admitted
assets of the kind the field belongs to**: a refused panelization source is not a missing
`description`. Conditions 36–38 are stage-one conditions whose corpus figures are
**sufficiency evidence that a field is worth having, never the test's input.**

**3. The search test specified a query that returns nothing.** Condition 36 required
`"connector THT 2 row 2.54 pitch header"` to return matches. **Measured across all 15,416
sources: 0 match all seven terms in name + `descr` + `tags`; 326 match if the
library-family name is also searched.** The word `connector` lives in the **library
directory** (`Connector_IDC`), not in any asset's own fields.

So the condition first required a decision, and §4.3 now makes it: **`library_family` is a
searchable column**, and matching is **case-insensitive substring over the union of
`library_family`, `name`, `description` and `tags`, all terms required.** The condition
names **one result that must appear** — `IDC-Header_2x08-1MP_P2.54mm_Latch_Vertical` — and
**one that must be excluded** — `PinHeader_2x08_P1.27mm_Vertical`, identical in family and
row/position count, **different pitch**, so a matcher that drops or ORs unmatched terms
returns it and fails. **The designer workflow, the index design and the performance test
now share one observable behavior**, which none of them had while the query returned zero.

**4. The basis register cited the wrong IPC-2578 code, and the error conflated
authorization with ranking.** `qualification_state` was cited to
`globalPreferredStatusCode`. Verified against the held standard note: `Approved` and
`Disqualified` are values of **`globalManufacturerPartStatusCode`**, while
`globalPreferredStatusCode` is a **ranking, 1 = first choice**. Corrected, and
`preference_rank` added as a **separate column**, because they answer separate questions.

**The ordering is now mandatory and one-way: eligibility first, then preference among the
eligible.** Condition 5's required case is three Parts under one Entity with a
**rank-1 disqualified** Part, chosen specifically to produce the negative control: **a high
preference rank must never promote a disqualified Part.** An implementation that sorts by
rank and takes the top entry returns it and fails — and that defect is **invisible to any
test where the disqualified Part has a low rank**, which is what the previous two-Part case
would have been.

**Two of these four were contradictions between sections of committed text** — the merge
instruction against §3.11, and the counting conflict between conditions 35 and 36 — and
both had survived multiple reviews by two sessions. **§11's sixth rule names the shape**
(a decision applied at one site and not swept for at its siblings) and **neither session
applied it to the acceptance section**, which is where both lived.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.29.

### 12.31 Revision 28 — five owner findings, two of them conditions that contradicted each other

**1. Condition 30 told an implementer to do what §3.11 forbids.** It required a footprint's
cut-out to *"appear in the resolved board outline and in fabrication output"*, while
condition 39 requires both to stay identical through placement, movement and removal. **An
implementer following 30 would have had to violate the owner's design rule to pass**, and
the two conditions sat nine apart in committed text. Condition 30 is **replaced** by the
DRC lifecycle: place across the edge → warning raised; move clear → **same warning
clears**; remove → outline and fabrication profile **still match the starting board**. The
clearing step is the half a place-then-inspect test misses, and the starting-board
reference catches a merge that is applied and imperfectly reverted.

**2. The native/import split was stated and then not applied to the numbered conditions.**
§9.5's two-stage rule says conditions 36–38 pass with **zero imports**, and those
conditions still instructed the tester to count source fields across 15,416 files and grade
percentages over 22,583 symbols. **Editing the rule without editing the conditions left the
contradiction in the only text an implementer runs.** All three now read on **authored
fixtures**: a footprint authored with description and tags; the two named search results
authored directly; one pin per decoration; an authored alternate; and the five
`symbol_meta` columns authored non-empty and reachable after reopen. **Every corpus figure
is relabelled sufficiency evidence** and moved to stage two, whose grading is now the
**intersection of three sets** — admitted, of the right kind, **and whose source declares
the field** — with the denominator stated alongside every fidelity figure.

**The swap-group test is now explicitly authored.** A unit with two pins in group 1 and
one in group 0, so **passing never requires inferring electrical interchangeability** —
the judgement §3.2's 2N7000/BS107 case shows a library must not make. The fixture states
the grouping; the test checks it survived.

**3. The cohort table assigned destinations before applying the refusal.** It gave all 87
`np_thru_hole`-only files to footprints and left two padless panelization files
unclassified. **Measured: of the 31 `Panelization.pretty` files, 27 are
`np_thru_hole`-only, 2 have no pads, and 2 are SMD — and those 2 are exactly the installed
baseline jumpers**, which is why they converted when the other 29 did not. R33 refuses the
**class**, so the refusal applies first: **60** np_thru_hole-only files become footprints,
not 87, and the no-pad cohort is **234**, not 236.

**And the floor's arithmetic is now shown rather than asserted.** Because R33 **retires two
installed assets**, reaching 13,145 visible requires **10,003 new** identities, not 10,001:
3,144 − 2 retired = **3,142 retained**, + 10,003 newly visible = **13,145 final visible**,
a **net gain of 10,001**. *"10,001 additions"* and *"13,145 visible"* are consistent only
once the retirements are counted, and **four counts are now reported separately —
retained, retired, newly visible, final visible after reopen** — because a report giving
only a net gain hides whether a retirement or a loss produced it.

**The re-import test gains a fourth fixture: a board pinned to a retired jumper.** R33
removes the class from the library and **must not remove it from a board that already uses
it** — the retired asset is absent from the picker while remaining **resolvable from that
board's pinned revision**. Retirement is a visibility change, not a deletion.

**4. The Part data dictionary was incomplete in a way the BOM test could not catch.**
`preference_rank` existed in the basis register, §4.6 and condition 5, and **not in the
normative `part_meta` column list**, which also permitted four qualification values while
the register named **ten** external status codes. Both are now specified: seven native
states rather than four, `preference_rank` as a nullable ascending integer with **1 = first
choice and null meaning *unranked* rather than *last***, and a mapping that accounts for
**all ten** external values.

Two mappings carry the weight. **`QualityHold` → `unqualified`**, with the external literal
kept in the basis, because a hold is *temporary* ineligibility and the temporary/permanent
distinction belongs in the basis rather than the state — a Part on hold must never appear
as an alternate while the hold stands. **`Nonpreferred` → `approved` plus a high
`preference_rank`**, the one value that maps to a **rank** rather than a state, since
treating it as ineligible would wrongly exclude a usable part. **An unrecognized or absent
value maps to `unrecognized`, which is not eligible** — not `candidate`, not `unqualified`,
never `approved` — because the fail-closed direction is the one that keeps an unknown part
off a BOM.

**5a. Two homes for the pin number, and which wins was unstated.** §3.1 permitted the
Unit's `Pin` *or* a Part↔Unit binding; condition 37 asserted the Unit's `Pin` flatly. The
resolution order is now defined: **the Unit's `Pin` carries the default, a binding may
override, and the resolved value is the override if present else the default** — silence in
a binding is not a value. **That order is what makes R11 work on 2N7000/BS107:** one
drawing, **one Unit**, two bindings. Without the override there would have to be two Units,
defeating *"1 symbol + 1 unit + 99 Parts"*; without the default every Part would restate
every number. Condition 37 now grades the **resolved** mapping for both Parts on a board,
with a negative control for a partial binding treated as a complete replacement.

**5b. Pad chamfer ratio and corner are independent.** `(chamfer_ratio 0.41)` states *how
much* and `(chamfer top_left)` states *which corners*, across **five distinct corner
combinations** in the 12 source files. A ratio with no corners is a magnitude with no
geometry; a corner set with no ratio is a selection with no dimension. **And the corner is
orientation-bearing** — `top_left` is in the pad's own frame — so condition 29 requires a
**ratio-only** specimen and a **rotated** specimen checked on its physical layer, because a
resolver applying the corner in board space chamfers the wrong corner on a rotated pad:
geometrically valid, visually plausible, and wrong.

**The search finding is closed at specification level**, confirmed against the owner's
independent reproduction: 0 of 15,416 match all seven terms on name + description + tags,
326 with library family included, the named IDC header matches every term, and the named
1.27 mm PinHeader misses exactly `2.54`, making it a valid negative control.

**Two of these five were contradictions between numbered acceptance conditions** — 30
against 39, and the two-stage rule against the conditions it governed. **Both were in the
acceptance section, and §11's sixth rule names the shape.** This is the second consecutive
revision where that held, which is itself the finding: **the acceptance section is where
this document's unswept supersessions accumulate**, because a rule added there is applied
to the rule's own text and not to the numbered items beneath it.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.30. The 10,001 net additions and 15,001
captured identities remain **acceptance targets**; demonstrating either requires an actual
DBV2 import, reopen and count.

### 12.32 Revision 29 — the native/catalog boundary drawn through the conditions themselves

**Owner-directed, with the instruction that another revision-history explanation would
leave the issues open.** Every change below is in an operative requirement or a numbered
condition.

**1. Four conditions made DBV2's verdict depend on a corpus conversion.** The §9.5
two-stage rule existed; these four sat outside it.

| was | now |
|---|---|
| **11** graded 3D fidelity *"across the whole corpus"* | **authored** `Package` with a **non-uniform (0.95, 1.08, 1.0)** scale round-tripping all nine values. The corpus half — 10,361 of 10,514, the 7 non-unit-scale files, 7,354 dangling refs, 496 multi-`attr` — is catalog Phase A |
| **26** said empty fields *"fails this specification"* | **WITHDRAWN.** Empty fields fail the **catalog's** Phase A acceptance; **DBV2's verdict does not move** |
| **36** required a `source-format:kicad` marker on an authored-fixture test | a **provenance marker** belongs in provenance and is absent from `tags`; the KiCad-specific literal is catalog work. *A `source-format:kicad` fixture has no place in a test that must pass on an empty store* |
| **27** instructed which primitives a converter drops | DBV2 must be able to **express** *"admitted, with a named primitive dropped"*; which primitives qualify is catalog work |

**The dividing line, stated once: DBV2 is responsible for a field existing, being typed,
round-tripping and being queryable. The importer is responsible for filling it.**

**2. R26 and R33 could not both be satisfied.** R26's accounting row verified it by *"322
measured corpus candidates install"* while **R33 refuses 29 members of that same cohort** —
27 `np_thru_hole`-only and 2 padless panelization files — so **at most 293 of 322 can
install under both**, and a bar requiring all 322 was unsatisfiable by construction. **R26
is now graded natively**: a designer authors, stores, finds and places an asset with zero
copper pads. How many corpus files land in that class is catalog arithmetic, reconciled
there against the refusal.

**And the cohort sentence was wrong in the direction that understates the yield.** It said
*"at most 60"* footprints. **60 is a measured count and a floor, not a ceiling** — the open
quantity is the **142** unclassified padless sources, which can only add. With 92 already
known graphic, the cohort's range is **60 to 110**, not *"at most 60"*.
> **CORRECTED in revision 30 (§12.33): the range is 60 to 202.** The sentence above
> subtracted the 92 logos a second time — they had already been removed to arrive at the
> 142. The operative figure is in §9.1; this entry is retained unedited per §12's reading
> convention.

**Active and retired identities are now counted separately.** A revision retained so a
pinned board still resolves is **not** an active admitted identity and never counts toward
an availability floor.

**3. Two inventories required what §4.13 reserves.** The `Footprint` field inventory
assigned **board cutouts and milled slots** to footprints, and the structured-payload list
**required board-profile contributions** — while §4.13 reserves whether a footprint may
carry any board-profile representation at all. **An inventory that requires one pre-empts
the reservation.** Both aligned: cutouts and slots are **reserved, not required**, and the
payload list says a board-profile entry enters only if the reserved decision ever
authorizes one.

**And condition 39 required a stale warning.** Its *"an applicable DRC warning remains
visible throughout"* spanned place, move **and remove** — which would demand a warning
after the connector is gone, contradicting condition 30's requirement that it **clear when
the cause does.** Condition 39 now defers to condition 30's lifecycle: raised while
crossing, **cleared when moved clear**, absent after removal.

**4. The purchasing model specified a state it gave the BOM no rule for.** `conditional`
permitted an alternate against a recorded condition, and nothing said how a BOM decides
whether the current design satisfies it; the acceptance summary still said only `approved`
may appear.

`qualification_condition` is now a required column when the state is `conditional`, stated
in **design-resolvable terms**, and the BOM behaviour is specified in **three** directions:
**qualifying** — appears as an approved alternate carrying the satisfied condition;
**non-qualifying** — absent from alternates, present in the **excluded set with the unmet
condition named**; **not evaluable** — not eligible, recorded as such, **fail-closed**.
Condition 5 grades all three on two designs, with the negative control that **silent
omission fails**: *"no such part"* and *"that part needs a 4-layer board and yours has 2"*
are different answers. **A satisfied condition confers eligibility, never preference.**

**And `Nonpreferred` invented a value it could not specify.** *"`approved` + a high
`preference_rank`"* is unspecifiable on an unbounded scale and left precedence undefined
against an authored rank. It now sets **`deprecated_preference`, a boolean flag, never a
rank.** `preference_rank` is **authored only** — an import populates it **solely where it
is null** — so **an explicit rank always wins and the external value is additive.**
Ordering among the eligible: authored rank ascending, `deprecated_preference` as tiebreak,
**null sorting after every explicit rank** rather than before.

**Kept unchanged, per the review:** the pin-resolution test following both Parts through a
shared drawing to the actual board pads including a partial override, and the chamfer test
distinguishing a ratio-only pad from a rotated pad with a selected corner. Both are the
shape DBV2 acceptance should take — **an authored native record, a designer action, and an
observable engineering result.**

**Three of these four were contradictions between operative clauses**, and all three sat
across a section boundary: a condition against the rule governing it, an accounting row
against a requirement, and two inventories against a reservation. **The third consecutive
revision where the acceptance and inventory sections carried the unswept supersession**
(§12.31).

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.31. The **10,001 net additions** and
**15,001 captured identities** remain acceptance targets; demonstrating either requires a
measured import, reopen and count.

### 12.33 Revision 30 — native sign-off becomes possible, and a double subtraction

**Owner-directed. Four findings, one of them an arithmetic error this document introduced
in its own revision summary.**

**1. Four more conditions required an importer that does not exist.** §12.32 drew the
boundary for condition 11 and applied it to four conditions; **four others sat outside
it**, and the consequence was that **DBV2 could not be signed off before the first
import.**

| condition | was | now |
|---|---|---|
| **3** | the `Fiducial.pretty` family must **import**, all ten | **NATIVE** — a designer **authors** a fiducial, places it, it renders. The family importing is DOWNSTREAM |
| **4** | *"report actual import results with remaining refusal causes"* | **NATIVE** — an authored zero-copper graphic and an authored hole-only asset each place. Import results are DOWNSTREAM |
| **18** | a native keepout capability graded by **counting 473 KiCad zones** | **NATIVE** — an authored keepout of each kind, with a mixed copper/non-copper span and five restriction kinds, surviving store, reopen and rebuild. The 473 and the `SPEC_110-xxx` specimen are DOWNSTREAM |
| **16** | a **full-corpus re-import** to demonstrate revision and pinning | **NATIVE** — two authored revisions of one asset, a pin, a refinement and a retirement. Bulk replay is DOWNSTREAM |

**The acceptance preamble now carries the rule rather than leaving it to individual
conditions.** Every condition takes a **NATIVE** or **DOWNSTREAM** marker; **a DBV2
candidate is accepted or rejected on the NATIVE set alone**, and a DOWNSTREAM failure does
not reopen that verdict. The test is one question: *could a designer do this on a Datum
that had never seen a KiCad file?* **If yes it is NATIVE, and the condition must be written
so it can be.**

**That is the fourth consecutive revision correcting the same class** — a rule stated and
not applied to the numbered items beneath it. Writing the rule into the **preamble**, where
it governs by default rather than by remembering, is the structural fix rather than a
fifth sweep.

**2. The delegations had no receiver, and the targets were at risk in the gap.** Revision
29 moved checks out of DBV2 and **changed only the DBV2 specification.** The receiving
draft is unratified, gitignored and another session's, so this document **cannot** add a
clause to it — and **a delegation with no receiver is a loss dressed as a boundary.**

New **§9.4A** records the handoff as **PENDING** with a ten-row register naming every
delegated check and marking each **unreceived**, including the three this review found
missing: **primitive-level drop findings**, the **`tags`-versus-provenance check on
imported assets**, and the two **population targets**. And both targets are restated
verbatim in that section, because **delegation is where a target goes missing**: the
**13,145** picker-visible floor with its 3,142 + 10,003 = 13,145 and net +10,001, and the
separate **15,001 distinct active captured identities**. Neither is relaxed and neither has
been demonstrated.

**3. A double subtraction, in this document's own revision summary.** §12.31 gave the
padless cohort's classification range as **60–110**. The 142 unclassified sources are what
**remains after** the 92 logos were removed — 236 − 2 panelization = 234, − 92 logos =
142 — so **subtracting the 92 again was wrong.** The range is **60 to 202**: floor 60 + 0,
ceiling 60 + 142.

**And the refusal attribution was wrong too.** A sentence assigned **all 31** of R33's
refusals to this cohort. **29 overlap it** — 2 in the no-pad 236, 27 in the
`np_thru_hole`-only 87 — and **the other 2 fall in neither**, being the SMD baseline
jumpers, which carry pads. §9.1 now states the subtraction order explicitly so the sequence
cannot be repeated out of order, and labels the result **possible classifications, not
yield.**

**4. The `conditional` state was specified without a representation two readers could
share.** `qualification_condition` was TEXT, so the BOM's three outcomes (§12.32) rested on
a field no two implementations would evaluate identically. It is now **a typed predicate**
— `{ subject, comparison, value, unit }` over design-resolvable facts, `comparison` one of
`>= | <= | == | in`, numeric values in the same exact units as every other authored
dimension — with **the minimum-layer-count fixture as the reference case**:
`{ board.copper_layer_count, ">=", 4 }`. **An unsupported subject makes the condition NOT
EVALUABLE**, which is fail-closed, and the supported subject list grows **by specification
rather than by an importer's guess.** A free-text note may accompany the predicate and is
**never the thing evaluated**.

**`qualification_state_basis` is declared non-projectable**: it is an `asset_triage`
criterion with the same two-authoritative-input treatment as the `origin` verdict, so
condition 15 already covers it and **a payload-only rebuild that loses it fails.**

**And the ranking fixture now fails predictably rather than luckily.** The disqualified
Part holds **rank 1 alone**, so an implementation that ranks before filtering returns it
**first** — not intermittently and not depending on a sort's stability. Two Parts were added
to exercise the new rules: **B before D** at equal rank 2 proves `deprecated_preference` is
a tiebreak, and **A before E** proves **null sorts last**, catching an implementation that
treats unranked as 0.

**Closed by this review:** the board-outline finding. The native field inventory respects
the reserved decision on cutouts, and condition 39 preserves the outline and fabrication
profile through placement, movement and removal while clearing the warning when the
violation ends.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.32. **Neither population target has been
demonstrated by a DBV2 import, reopen and count.**

### 12.34 Revision 31 — the native list becomes executable

**Owner-directed. Four findings, plus two closures.**

**1. The preamble promised one marker per condition and 34 of 39 carried none.** Audited:
**34 carried neither** marker in their own text and **5 carried both** — conditions 3, 4,
16, 18 **and 25**. A verdict rule that exists only in a preamble is not a verdict.

Every condition now carries an explicit **`[NATIVE]`** or **`[DOWNSTREAM]`** marker, and
**the conditions containing both assertions are split into separate identifiers** —
`3N/3D`, `4N/4D`, `16N/16D`, `18N/18D`, `23N/23D`, `27N/27D`, `28N/28D`, `31N/31D`,
`34N/34D`. New **§9.4B** enumerates the complete native set in one table, so **the DBV2
sign-off list is readable at a glance and runnable from an empty store.**

**Condition 16 was the worst case and is the clearest fix.** After assigning bulk replay
to onboarding it **still instructed the tester to re-import the full corpus and failed the
whole condition if that run failed** — leaving DBV2's revision semantics graded by an
importer. **16N now ends exactly where the owner specified:** the pinned board reopens on
Rev_A, Rev_B is selectable, the refinement survives, and **retirement preserves the second
board's pin.** **16D** carries bulk replay, and the text states that *16D's result does not
affect 16N's verdict, and 16N does not require 16D to have run.*

**2. The handoff register was right in disposition and imprecise in content.** The
onboarding draft **already owns corpus field fidelity in general**; what awaits receipt is
narrower — **the revised denominator** (admitted ∩ right-kind ∩ source-declares-the-field),
**the named fixtures**, and **the population commitments.** §9.4A now states that
distinction and marks which register rows are a revised denominator rather than a new
subject.

**And condition 23 had no register entry at all** while still grading conversion of the
181 source annotations. It is split: **23N** authors, stores and uses each supported
constraint type — a dimension object, a keepout with a named restriction, a board-edge
reference, a stackup requirement — and **23D** carries the conversion, bounded by H-11.
Four further rows added for 28D, 31D, 34D and 35. **Native DBV2 is responsible for
authoring, storing and using each supported constraint; source classification and
conversion results are onboarding's.**

**3. The BOM fixture had a name collision and the rebuild proof did not test what it
claimed.** The ranking test said *"three Parts"*, listed **five**, then added a
**conditional Part D** after D was already in use as the deprecated approved alternate —
so the two cases read as one. The conditional Part is now **F**, and the count is stated
as five plus a sixth. §4.6's remaining TEXT definition of `qualification_condition` now
**references §4.3's typed predicate** instead of restating it loosely.

**Condition 15 could pass without exercising qualification retention at all**, because its
fixture creates only an `origin` verdict. It now requires a **`qualification` basis
populated before the rebuild** — `QualityHold` is the specified fixture, since it maps to
`unqualified` while the literal is retained — and asserts **both** that the literal
survives **and** that the Part remains excluded from BOM alternates. *A rebuild preserving
the state but losing the literal passes a column check and fails an audit; one losing the
state silently makes an ineligible Part eligible.*

**4. The header described a status the manifest had already superseded.** It still called
this document an **unclassified orphan** with a failing gate. Verified: the manifest
carries `class: pending`, and `check_spec_governance.py` exits 1 naming **only**
`specs/LAYER_IDENTITY_REMAP_SPEC.md`. The header now records the owner's classification,
what promotion to `governed` requires, and marks its two superseded statements as such
rather than deleting them.

**Closed by this review:** the cohort arithmetic — 60–202 possible classifications and 29
overlapping panelization refusals.

**And the related claim this review asked be removed is withdrawn:** *"removing the guard
recovers the 87 outright"* presented an **unmeasured conversion outcome as certain.**
`convert.rs:50` is the **first** guard those files reach and later guards remain able to
refuse; what is measured is the **cohort**, not the recovery. How many of the 87 — or of
the 60 surviving R33's refusal — actually convert needs a run.

**The downstream targets are intact and undemonstrated:** 3,142 retained + 10,003 newly
visible = **13,145 picker-visible after reopen**, a net gain of **10,001**, plus the
separate objective of **15,001 active captured footprint identities.** Actual yield remains
unverified pending a DBV2 import, reopen and count.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.33.

### 12.35 Revision 32 — the last four native/corpus leaks, and a native test for R33

**Owner-directed. Four findings, three of them conditions still reaching for a corpus and
one a governance rule that had drifted from the document it governs.**

**1. Two native conditions still required conversion.** Condition **29** said an unnamed
copper land *"imports"* — now **authored** in Datum, with the footprint reopened and the
copper surviving without creating a `PackageTerminal`; that such a land *arrives from a
KiCad `custom` pad* is conversion and is downstream. Condition **32** already had a
sufficient native test — two Parts on one drawing, each net reaching the correct board pad
— and carried a **434-group / 4,260-symbol regression** besides; that regression grades a
corpus-wide decision and is now **32D**.

**The register also referenced an undefined `11D`** and omitted three obligations the
split had created. `11D` is now an identifier on condition 11's downstream half, and four
rows are added: **repeat condition 36's search on the imported catalog**, **symbol and pin
fidelity on admitted symbols**, **recorded losses for the 12 unsupported `group` assets**,
and the 32D regression. Short references only — **the conversion procedures belong in
onboarding**, and reproducing them here would be §12.24's contamination in a new place.

**2. R33 had no native coverage at all, and condition 39 cannot substitute.** All of
condition 35 was downstream, which left a real hole: **a library could admit a mouse-bite
panel feature as an ordinary footprint, leave the authored board outline untouched, and
pass condition 39** — because 39 grades only that the outline is unchanged. The asset
would then exist in the native model, which is precisely what R33 forbids.

**35N** now requires that **authoring a panel feature as a library footprint is REFUSED**,
with a reason naming the absent panel scope. **The refusal is the capability under test:**
R33 says a panel is a separate design scope, and a library that merely declines to merge
geometry has not implemented that. **Condition 39 tests the outline; 35N tests the asset
model.** The 31 source dispositions stay in **35D**, and a board already pinned to a
retired panelization revision **still resolves it** — R33 removes the class from the
authoring surface, not from a design that already used it.

**3. An importer could pass 16D while overwriting a designer's work.** 16N verifies
refinement survival **before** the importer runs; 16D checked bulk success, deduplication
and both jumper dispositions — **all three of which can hold while a refined revision is
silently replaced.** 16D now carries **the importer's own preservation test**: the
populated store must hold an asset with a local refinement and a board pinned to its
earlier revision, the replay must carry an upstream change **to that same asset**, and
after the replay the new revision is available, the refinement survives **including its
`asset_triage` record**, and the pinned board reopens with its original geometry.

**That is 16N's assertion re-run against the importer rather than against authored
fixtures. 16N proves the store's semantics; 16D proves the importer respects them**, and
native sign-off stays independent of both.

**4. The promotion rule had drifted from the document it governs.** The manifest's
`remediation` field required *"a producibility check for all 34 acceptance conditions"* —
there are **39**, ten split into N/D identifiers — and *"a numbered decision for
BoardProfileContribution"*, while **§4.13 now records that question as RESERVED** and H-14
as a reserved product question rather than a pending gate. **No mechanism is specified, so
there may be nothing to decide.**

Both are corrected in the manifest and **flagged there and in the header as owner
decisions**, so implementers read one promotion rule rather than two. Promotion now
references **§9.4B's NATIVE set** rather than a count.

**And one gap recorded as arithmetic rather than process: conditions 8 and 10 cannot
produce a pass/fail verdict today.** Both grade against **H-6's** undefined thresholds.
**Until R2's ceiling and floor and R6's index budget are derived, the NATIVE sign-off list
is incomplete by arithmetic, not by omission** — no candidate can be fully signed off
however well it performs.

**The footprint commitment is intact and undemonstrated:** 3,142 retained + 10,003 newly
visible = **13,145 picker-visible after reopen**, net **+10,001**, plus the separate
objective of **15,001 active captured footprint identities.** Revision 31's withdrawal of
the *"recovers all 87 outright"* claim stands. **Actual yield still requires a measured
import, reopen and count.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.34.

### 12.36 Revision 33 — the index was stale, and a first-refusal count had become a population

**Owner-directed, with the instruction to re-run the comparison against the finished draft
before reporting it closed. Done, and the result is at the end of this entry.**

**1. §9.4B was written by hand and not re-extracted after the splits.** The owner's
independent extraction and mine agree:

| | missing from index | stale in index |
|---|---|---|
| **native** | `32N`, `35N` | `32`, **and `11`** |
| **downstream** | `11D`, `32D`, `35D` | `35` |

My extraction found **one more stale entry than the owner's** — `11` as well as `32`,
because condition 11 had been split without the plain identifier being retired.

**And two handoff rows pointed at NATIVE identifiers** — the imported-catalog search at
`36` and symbol fidelity at `38` — which is a downstream obligation addressed to a native
test. Conditions **36 and 38 are now split**, so those rows point at **36D** and **38D**,
and the replay row points **directly at 16D** rather than at the condition number, so the
receiving session gets the full test rather than a pointer to its native half.

**The index now states that it is DERIVED, and that a stale index is a defect of its own**
— any change to a condition's identifier requires re-extracting it, and the comparison is
mechanical: pull every identifier carrying a bracketed verdict from the numbered
conditions and diff against the two lists. The header's stale *"ten split"* count is
removed; the manifest's promotion rule already points at §9.4B rather than a count
(§12.35).

**2. The panelization refusal could not tell intent from geometry.** 35N described *"a
drill-and-rout pattern"*, while **R26 requires a legitimate hole-only mounting footprint to
be accepted** — and the two are **geometrically indistinguishable**, both being non-plated
holes in a row. A refusal keyed on hole patterns would reject lawful mounting hardware.

**What is refused is now the designer's explicit request for panel scope**: an asset
**declaring a panel-scoped feature kind** — break tab, mouse-bite, v-score — a feature
whose declared purpose is **separating one board from another**. That is **a named intent
the designer supplies, not a shape the library infers.** Three assertions, and the second
is what makes the first meaningful: the declared feature is **refused**; **an ordinary
hole-only mounting footprint with a similar pattern is ACCEPTED**, and an implementation
that refuses it **fails for having built a geometry filter instead of a scope boundary**;
and **querying active assets after the refusal shows it absent**, since a refusal that
reports an error and still stores the asset has not refused.

**The pinned-retired check is separated out** rather than folded in: *what the library
accepts* and *what an existing design keeps* are two different questions. **DBV2 designs no
panel tooling** — only that a declared panel feature is not a library asset.

**3. A register row carried a first-refusal count as a population.** It called for findings
on *"the 12 unsupported `group` assets."* **12 is the census's first-refusal count** — files
whose *first* refusal was `group`. Measured over all 15,416 sources: **44 files carry a
top-level `(group …)`**, of which **10 are `Panelization.pretty`** and refuse under R33 on
a different ground.

**A test written against 12 would miss 32 group-bearing sources.** 27D now accounts for
**all 44**, requires a **recorded finding wherever an ADMITTED asset loses group
semantics**, and **reports refused sources separately** — the 10 panelization refusals are
not group-semantics losses and must not be counted as either. Same first-refusal
limitation that makes every yield figure here a projection (§11).

**Closed by this review:** condition 16D's replay, which applies an upstream change to the
same asset carrying a local refinement and a pinned board, then verifies the new revision,
the retained content and triage record, and the board's original geometry.

**RE-RUN AGAINST THE FINISHED DRAFT, as instructed:**

```
operative NATIVE 36 | indexed 36 | missing none | stale none
operative DOWN   17 | indexed 17 | missing none | stale none
```

**The index header counts are corrected to 36 and 17** — my first draft of this revision
wrote 37 native, which the re-run caught. **That is the instruction earning its keep: the
check found an error introduced by the fix for the error it was checking.**

**The population commitments are intact and undemonstrated:** **13,145** picker-visible
after reopen, net **+10,001**, and the separate objective of **15,001 active captured
footprint identities.** Actual yield remains unverified pending a measured import, reopen
and count.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.35.

### 12.37 Revision 34 — consistency pass, and one dependency closed from outside

**Owner-directed bounded consistency edits. Three, plus one stale note the pass exposed.**

**1. Two operative clauses still carried the retired `group` population.** §4.11 and
condition **28D** described *"the 12 `group` assets"* as the affected set. **12 is the
census's first-refusal count**, and condition 27D now accounts for **all 44 group-bearing
sources** with the **10 panelization files reported separately** under 35D. Both clauses
point at 27D's accounting instead of restating a number; the §12.36 history keeps the
original wording per §12's reading convention.

**2. The cached split count was stale in two places and is removed rather than
corrected.** The header and the governance manifest both said **ten** conditions split
into N/D identifiers. **The operative count is 14** — 3, 4, 11, 16, 18, 23, 27, 28, 31,
32, 34, 35, 36, 38. Rather than write 14, **both now reference §9.4B and name no count at
all**, because a cached count goes stale the moment a condition is split, which has now
happened twice. §9.4B is derived from the operative conditions and is the only authority
for the set.

**3. Every remaining handoff row carries an exact downstream identifier.** Six pointed at
bare condition numbers — `3`, `4`, `18`, `27`, `36` and `35` — which is a downstream
obligation addressed to a condition that now has two halves. They are now **3D, 4D, 18D,
27D, 36D** and **35D**, the last also naming **both installed baseline jumpers'
disposition** so the receiving session gets the whole obligation rather than the refusal
count alone.

**4. And the pass exposed a note this document had been carrying as a live gap after it
closed.** §3.5 stated that `docs/standards/` is *"present on disk and untracked in git"*
and that its citations are *"unresolvable for a new reader."* **Verified: the directory
was committed in `3ffe2226`** — *"track the conformance notes and withhold the source
texts"* — by another session, with `source/` still excluded per `.gitignore:92` exactly as
§6.1 requires. **So every standards citation in §3.5, §3.6 and §4.5 now resolves in a
clean checkout.** The note is updated; **`.datum/` remains untracked**, so the design
record is still not citable (§3.1).

**The governance gate now passes.** `check_spec_governance.py` exits **0** — 596 specs
classified, 499 governed, 63 doctrine, 5 pending, 29 historical — because
`specs/LAYER_IDENTITY_REMAP_SPEC.md` was classified in `f5729ce2` by the session that owns
it. **That was not this session's to clear and it is not claimed here**; the sole remaining
orphan line is gone.

**Two of the four edits in this revision are the same defect in different places: a number
cached in prose that a later change invalidated** — the `group` population and the split
count. §9.4B's derived-index rule (§12.36) addresses the identifier case; **these two were
outside it**, which suggests the rule's real scope is *any count restated away from where
it is measured*, not just the index.

**The population commitments are unchanged and undemonstrated:** **13,145** picker-visible
footprints after reopen, net **+10,001**, and **15,001 active captured footprint
identities.** Actual yield remains unverified pending the import and reopen run.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.36.

### 12.38 Revision 35 — two stale statements the previous pass left behind

**Owner-directed, bounded. Both items are statements that were true when written and
stopped being true before this revision.**

**1. The last bare condition reference in the handoff register.** The 3D-model-fidelity row
pointed at `cond. 11` when the operative downstream test has carried the **11D**
identifier since §12.36. **Corrected.** Re-checked across the whole register: every row now
carries either an exact N/D identifier or a bare number that is correct because the
condition is not split — `26` is wholly downstream and `§3.3` / `§9.1` are section
references, not conditions. **35D was already correct**, as the review notes.

**2. The header reported the governance gate failing.** It recorded
`check_spec_governance.py` exiting **1** and naming `specs/LAYER_IDENTITY_REMAP_SPEC.md`.
**Verified standalone, exit code read: the gate exits 0** — *596 specs classified: 499
governed, 63 doctrine, 5 pending, 29 historical.* That draft was classified in `f5729ce2`
by the session that owns it; **not this session's to clear and not claimed here.**

**And the header now states what a passing gate does NOT mean**, because the two are easy
to conflate: **DBV2 remains `pending`.** The gate checks that every specification is
*classified*, not that any classification is `governed`. A reader seeing a green gate
should not infer a promotion.

**Both of these are the §12.37 pattern once more — a status cached in prose that a later
change invalidated** — and in both cases the later change was made by **another session**,
which is the harder variant: §11's state-claim rule says to verify a claim about an
artifact's current content, and a status that was accurate when written goes stale with no
edit to the sentence that carries it. **Three revisions running have found at least one of
these.** The durable fix is the one §9.4B already applies to identifiers: state a status
where it is measured, or reference the thing that measures it, rather than restating it.

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.** Actual
yield still awaits the import and reopen run.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.37.

### 12.39 Revision 36 — the marker sweep proved coverage, not correctness

**Owner-directed. Three conditions, and the provenance of the miss is the most useful part
of this entry.**

**The sweep that assigned every verdict could not have caught these, and its own commit
body says why.** `b969213e`'s problem statement was marker **coverage** — *"34 carried
neither in their own text and five carried both"* — and its proof line was marker
**presence** — *"zero unmarked after"*. **Condition 9's text is byte-identical across that
commit; only `**[NATIVE]**` was prepended.** So the sweep established that **every
condition HAS a verdict. It did not establish that any verdict is RIGHT.** Those are
different claims and only the first was proven. The same pass caught *"re-import the full
corpus"* on condition 16 and split it — and missed the identical dependency in two other
phrasings.

**1. Condition 9 asserted "full corpus scale" on a list premised on an empty store.**
§9.4B states that premise three times with no carve-out — *"authored fixtures in an empty
store with zero imports"*, *"no converter in existence"*.

**Moving it downstream would have been the wrong fix, and the reason is structural:
DBV2-R2 is MANDATORY and condition 9 is its only measurement vehicle.** Conditions 8 and
10 grade against thresholds but take their numbers from here. Move 9 to §9.5 and a
candidate becomes acceptable on the native list with **zero performance evidence**, while
the §9 preamble decides acceptance on that list alone.

**What the requirement needed was a row count, not a provenance** — §5.2 already treats
corpus size as a scale parameter, naming 3,144 against 13,658 and refusing to call the
ratios speedups because the populations differ in size. So **9N** populates the store **by
native means** to **≥13,658 footprint identities** with a **named distribution**: the
anchor `mounting='smd' AND pad_count=2` must return **1,099 rows, 8.0% selectivity**,
asserted *before* any timing. **That clause is load-bearing — 15,000 identical generated
assets would make every index measurement meaningless.** **9D** re-measures on the
converted catalog, and *if the two diverge the fixture was unrepresentative and the
fixture is the defect, not the store.*

**And 9N is what finally discharges §5.2's own outstanding debt:** that every figure in it
is a Python harness and **the Rust-path cost is UNMEASURED.**

**GAP, named rather than left for an implementer: no native population harness exists or
is scoped anywhere** — zero occurrences of generated fixtures at scale before this
revision. **§8 H-18**, and it is not a convenience: without the harness, mandatory R2 has
no native measurement and conditions 8 and 10 have no numbers to grade.

**2. Condition 17 had one ungradeable assertion and one that passed VACUOUSLY.** The
second is the nastier. *"Zero s-expression payloads in `content`"* is **true by
construction in an empty store** — it would **pass vacuously, which is worse than failing,
because it reads as evidence.** Same hazard class as the `layers.rs:630` path excluded
from condition 33: **a path that cannot exhibit the defect reads as a pass.** Moved to
**17D**, where a release built from a store that *did* contain source gives the assertion
something to disprove.

The ungradeable one: *"a repaired footprint appears exactly once after the source payload
is removed"* — §6.2 defines *repaired* as refusal suppression keyed on **source locator and
source-file fingerprint**, and an empty store has none of those and no payload to remove.
Also **17D**.

**17N keeps what is genuinely native, and one bullet is strengthened rather than moved:**
every shipped footprint's closure resolves, graded by authoring a footprint whose package
or padstack is *excluded* from the release and confirming the release is **refused** rather
than shipped with a dangling reference. **That is a real test on authored assets**, where
the vacuous version was not.

**3. Condition 12 said "rebuild twice from source", and "source" means KiCad source** at
§3.1 and §6.1 — which would make the condition ungradeable natively. Condition 15 already
states the rebuild's inputs precisely as **the payload and `asset_triage`**. Corrected to
*"from the stored payload"*, with the ambiguity named so a future reader does not re-insert
it. **Wording only; the condition was always producible.**

**The index was re-extracted, as §9.4B requires of any identifier change**, and the check
it specifies run on itself: **36 native, 19 downstream, zero missing and zero stale on
either side.** The two new splits took it from 17 downstream to 19.

**NOT examined, and worth stating because it is the obvious next question: fixture
SUFFICIENCY.** Whether the conditions naming authored fixtures have fixtures that actually
exercise what they claim to grade is unexamined. **Condition 15 is this document's own
proof that it matters** — it was revised because its fixture *"creates only an origin
verdict, so it could pass without exercising qualification retention."* That audit should
run against the corrected list rather than a previous one.

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.** Actual
yield still awaits the import and reopen run.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.38.

### 12.40 Revision 37 — the edited tests, read as an implementer would run them

**Owner-directed bounded corrections, with the instruction to read each edited test as an
implementer and name the faulty behaviour it would catch. That read-through is below, and
it is the point of the revision rather than a postscript.**

**1. 9N and 9D are reproducible.** The comparison is **pinned** — exactly **13,658**
footprint identities and exactly **1,099** anchor matches, both asserted before any
timing — and **three timed workloads each state their returned fields**, because the
returned fields are what decide whether the index is covering:

| workload | returned fields | why the fields matter |
|---|---|---|
| **index-only** | `id` only | every column is in the composite index, so the plan must read `COVERING INDEX` and touch no table page |
| **row-fetching** | `id`, `name`, `drilled` | `name` is **not** indexed, so the plan must fetch table rows |
| **enumeration** | `id`, `name`, `pad_count`, `mounting`, `drilled` | R2's agent half |

**The enumeration workload's unit is stated: sustained ROWS PER SECOND** over the full
13,658-row scan, median of ≥20 repetitions with min and max. *A latency figure answers the
human half of R2; only a sustained rate answers the agent half, and R2 binds both.*

**9D's tolerance is derived from 9N and recorded before 9D runs** — the band is 9N's own
observed spread, written into 9N's results **before the converted catalog is measured**. A
tolerance chosen after seeing 9D's numbers is the after-the-fact artifact PM051 forbids and
§12.1 already caught once on R2's ceiling.

**And a divergence now opens an INVESTIGATION rather than assigning a cause.** The previous
wording said *"the fixture is the defect, not the store"* — **that prejudged the answer.**
Three causes are live and the evidence distinguishes them: an unrepresentative fixture
(compare selectivity and row count), a structurally different catalog (compare the recorded
plans), or a dependence neither population captured (compare cold against warm). **The
cause is named from the comparison, never from the timing.**

**2. 17N and 17D have controls.** 17N now **publishes and reopens an ELIGIBLE footprint
first** — package and all padstacks present, affirmative origin pass, release succeeds and
the closure resolves — **then** excludes **one** dependency and requires refusal. 17D checks
the picker on **both sides**: the repaired footprint appears **exactly once**, and an
unrelated **unrepaired** refusal **remains visible**.

**3. Condition 12 edits the overridden element itself.** The previous case moved a pad while
*"the silkscreen mark stays"* — which tests that an **untouched** element keeps its override.
Now the override is placed on **one specific mark** and **that same mark** is edited in the
next revision. Deletion and look-alike cases retained.

**4. The register carries 9D and 17D** with what onboarding must demonstrate. Conversion
procedures stay in the onboarding specification. Register integrity re-checked: 17 rows,
**one** bare condition reference and it is `26`, which is correct because 26 is not split.
Index re-extracted: **36 native, 19 downstream, zero missing, zero stale.**

#### The implementer read-through: what each edited test catches

| test | faulty behaviour it catches |
|---|---|
| **9N pinned counts** | A fixture at the right row count with the **wrong distribution** — 13,658 near-identical assets. Every index measurement would look excellent and mean nothing, and the defect is invisible in a timing figure |
| **9N returned fields** | An implementation whose *index-only* query is fast because it quietly fetches rows and whose plan was never read. **Specifying `id` only makes `COVERING INDEX` checkable**; the row-fetching variant then proves the index is not covering by accident |
| **9N rows/second** | A store with excellent per-query latency that **collapses under sustained enumeration** — exactly the agent-pacing failure R2's second half names, and wholly invisible to a latency-only measurement |
| **9D pre-recorded band** | A tolerance widened after the fact to admit a result that missed. The band exists before the number does |
| **9D investigate-first** | **Misattribution.** The previous wording would have had an implementer blame the fixture for a divergence that was the store's, and stop looking |
| **17N positive control** | **An implementation that refuses every release.** A refusal-only test is fully satisfied by it, and the bug ships as a passing gate |
| **17N one excluded dependency** | A refusal that **fires for the wrong reason** — exclude several and any one of them explains it, so the attribution is unearned |
| **17D exactly once** | Both directions of one bug: a **stale refusal surviving beside the repair** (twice), and **over-suppression hiding the repair** (zero) |
| **17D unrepaired stays visible** | **Wholesale suppression once source is dropped** — which passes the exactly-once check and is the likelier defect, since suppression is easier to over-apply than to apply precisely |
| **12 edit the same mark** | An identity scheme that survives a **neighbour** changing but **re-mints when the element itself changes** — the §3.1 defect where identity is derived from content that an edit alters. The previous case could not reach it |

#### Acceptance decisions that still lack evidence

Reported as instructed. **They are NOT all owner-held, and conflating them would route
two of the three to the wrong place:**

| | what it actually needs |
|---|---|
| **H-6** | a **DERIVATION under PM051** — basis, representative evidence, configuration, limits and product rationale. The owner ruled 2026-11-23 that *"these are not owner derrived values"*; **a signature cannot supply a missing derivation** (§12.1 withdrew that framing once already) |
| **H-18** | an **owner SCOPING decision** — whether the population harness is DBV2 implementation work or a separate unit. This one is his |
| **fixture sufficiency** | **AUDIT work** — reading the remaining conditions as an implementer would run them. Neither a decision nor a derivation |

1. **H-6 — conditions 8 and 10 cannot return a verdict. Needs a PM051 derivation, not a
   decision.** R2's latency ceiling and throughput floor and R6's per-asset index budget
   are **underived**. 9N now produces the measurements; **there is still nothing to compare
   them against**, and 9N's §5.2 reference column is an order-of-magnitude reference
   explicitly **not** a pass threshold.
2. **H-18 — 9N is specified and not runnable. Needs an owner SCOPING decision.** No native
   population harness exists or is scoped, so the vehicle for mandatory R2 **cannot be
   executed today**. The decision is where the harness belongs — DBV2 implementation work
   or a separate unit — not what its thresholds are. **H-6 and H-18 together mean R2 has
   neither a threshold nor a way to measure against one**, and they are different kinds of
   gap.
3. **Fixture sufficiency is unexamined — this is AUDIT work, not a decision.** Whether the
   conditions naming authored fixtures have fixtures that exercise what they grade is
   untested. **Condition 15 is this document's own proof it matters**, having been revised
   because its fixture created only an origin verdict. This revision strengthened five
   tests on that axis **and found a real defect in each**; the other thirty-odd have not
   been read this way, and **nothing needs deciding before that reading can happen.**

**And the §9.4A register remains unreceived in full** — 19 downstream identifiers and both
population targets with no receiving document, pending `.datum/` being tracked or a tracked
import specification.

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.39.

### 12.41 Revision 38 — the benchmark does not get to shape the schema

**Owner-directed. Two corrections, and the first carries a principle worth stating
separately from the edit.**

**1. 9N's workloads are now NATIVE DBV2 queries, and no field was added to make them
match.** The §5.2 figures were taken on a prototype whose schema **is not this one** —
`fp_meta`, `mounting`, `id`, and **`drilled`, which is not a `footprint_meta` column in
this specification** (verified: it appears only in §5.2's prototype discussion). The
previous revision wrote the prototype's column list into a native acceptance test.

Each workload now states its native query, **which identity the Rust API returns, and which
native metadata fields it materializes:**

| workload | returns | materializes | plan must show |
|---|---|---|---|
| **index-only** | `asset_uuid` | nothing further | **covering** use of `(mounting_technology, pad_count)`, no table page touched |
| **row-fetching** | `asset_uuid` | `name`, `package_code` — **neither is in that index** | index seek **plus a row fetch** |
| **enumeration** | `asset_uuid` | `name`, `mounting_technology`, `pad_count`, `package_code` | **full scan** of `footprint_meta` and no other relation |

**The identity is `asset_uuid`**, because `footprint_meta` is keyed
`(asset_uuid, revision_digest)` (§4.3) and the revision is fixed by the caller's workspace
head — so a lookup yields **asset identities, not row ids**. The prototype's `id` was a row
id and would have been the wrong thing to return.

> **RELOCATED to §4.3's basis register as forbidden code B (revision 42) — that is the
> operative home, and this note is history.** The principle, stated because it will recur:
> **adding a database field solely to reproduce a benchmark would let the benchmark dictate
> the redesign.** `drilled` would have been
> exactly that — a column with no entry in §4.3's basis register, existing only so a
> historical measurement could be re-run verbatim. **This is §11 rule 8 in a new costume:**
> rule 8 says a corpus cannot tell you its model is right, and the same holds for a
> benchmark. The measurement would be choosing the model.
>
> **What carries across is the SHAPE of the comparison — an index-only lookup against a row
> fetch at one scale — not the column list.** Which is why each workload asserts its **query
> plan** and not only its time: the plan is what makes "index-only" a checkable claim in any
> schema. The §5.2 column is retained as **historical evidence and an order-of-magnitude
> reference, explicitly not a pass threshold** (H-6 holds those).

**2. H-18 is aligned to 9N's pinned run** — **exactly 13,658** identities and **exactly
1,099** anchor matches, where it had said *"≥13,658"*. A harness built to a floor rather
than to the pinned figure would not reproduce the reference run, which is the whole purpose
of pinning it.

**3. And §12.40's "all three are owner-held" was wrong — it would have routed two of the
three to the wrong place.** The corrected attribution:

| | what it needs | who |
|---|---|---|
| **H-6** | a **PM051 DERIVATION** — basis, representative evidence, configuration, limits, product rationale | not the owner; **the owner ruled these are not owner-derived values**, and §12.1 withdrew that framing once already |
| **H-18** | a **SCOPING decision** — is the harness DBV2 implementation work or a separate unit | **owner** |
| **fixture sufficiency** | **AUDIT work** — reading the remaining conditions as an implementer would run them | neither decision nor derivation; **nothing needs deciding before it can start** |

**Calling all three owner-held parked two of them behind a signature that cannot supply
what they need.** A derivation is not granted and an audit is not approved — only H-18 is
actually waiting on him.

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.40.

### 12.42 Revision 39 — the queries were reading revisions the workspace never selected

**Owner-directed. One defect, and it was a correctness defect in the test rather than an
imprecision.**

**All three of 9N's workloads queried `footprint_meta` with no revision restriction.** That
relation is keyed `(asset_uuid, revision_digest)` and **retains superseded and retired
revisions** — retirement is a visibility change, not a deletion (§6.2, §9.1). So as
written, every workload **read revisions the workspace does not select**, and the two
pinned counts were not merely imprecise but **unmeasurable**: a single asset with three
retained revisions contributes three rows to a 13,658 identity count and up to three to a
1,099 match count.

**Fixed: each workload returns exactly one row per asset at that asset's workspace-selected
revision, and the restriction is INSIDE the timed path** — it is a cost of answering the
question a designer actually asked, so excluding it measures a query no caller can issue.

**And the already-resolved-projection case is answered rather than left open.** If an
implementation serves these from a materialized view, a cached selection table or a
resolver-held snapshot, **the measurement names it and states whether resolving it is
timed.** Resolution **counts**, unless the projection is genuinely persistent and
incrementally maintained — in which case the measurement says so and **reports the
maintenance cost separately.** *An unnamed, pre-warmed projection makes the figure
unreproducible and flatters it, which is the same failure as a tolerance chosen after the
fact (§12.40).*

**The control is the part worth keeping.** One asset with two retained revisions — an
**older two-pad SMD** revision under a **current four-pad** revision — and two assertions:

| assertion | defect caught |
|---|---|
| the two-pad anchor **excludes** that asset; the match count stays **exactly 1,099** | a missing restriction matching the **superseded** revision and inflating 1,099 |
| enumeration returns its **current** revision **exactly once**; the identity count stays **exactly 13,658** | the same omission in the scan, returning the asset **once per retained revision** |

**Both assertions land on counts the condition already required**, so a missing restriction
does not produce a suspicious-looking query — **it produces a fixture that fails its own
pre-timing assertions, before any measurement is taken.** The two pinned counts stop being
only the scale and become **the detector.** *And the four-to-two pad shape is deliberate: a
revision that changes an INDEXED PREDICATE column is the one an unrestricted query gets
wrong, where a revision changing `name` would pass both counts unnoticed.*

**What this exposed is larger than the test, and it is recorded as §8 H-19: there is NO
revision selector in this specification.** No `is_selected` column, no selection relation,
no resolved projection. **So 9N's queries cannot be written today** — a second reason,
independent of H-18's missing population harness.

**And revision 38's phrase *"the caller's workspace head"* is withdrawn here.** I introduced
it in that revision and **it is defined nowhere in this document** — it read as a settled
mechanism while naming nothing, which is the failure mode §11's basis vocabulary exists to
prevent. *Left standing, an implementer would have gone looking for it.*

**H-19 reaches past acceptance, which is why it is a hole and not a test fix:**

- the **13,145 picker-visible** commitment is a **selection claim**, and §9.1 counts active
  and retired identities separately — both need the same mechanism;
- **whether the index-only workload can stay covering depends on how selection is
  represented**, because a join to a selection relation is **not** a covering index lookup.
  So the answer shapes **§4.4**, not only §9.

**Its decider differs from the other three gaps, and the §12.41 correction applies again:
H-19 is a SCHEMA question for this specification to answer** — not an owner decision, not a
PM051 derivation, not audit work. It needs a §4 clause, and a numbered decision if it
introduces a new mechanism.

**The pinned assertions are retained unchanged** — exactly **13,658** identities, exactly
**1,099** anchor matches — and the index was re-checked: **36 native, 19 downstream, zero
missing, zero stale.**

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.41.

### 12.43 Revision 40 — H-19's premise was false; the selector already exists

**Owner-corrected. Revision 39 recorded a hole on a premise I did not check, and the
premise was wrong.**

**I wrote that this specification defines no revision selector — "no `is_selected` column,
no selection relation, no resolved projection."** `workspace_heads` exists, and it exists
in **all three places I would have had to look:**

| where | what it says |
|---|---|
| governed `SHARED_LIBRARY_ASSET_SPEC.md` §9.B | *"workspace/branch identity + asset UUID; **exact selected revision**; generation guard"* |
| **§7.2 of this very document** | lists `workspace_heads` among the relations that **continue to govern pending assessment** |
| live Rust schema | `CREATE TABLE workspace_heads(asset_uuid TEXT PRIMARY KEY, revision_digest TEXT NOT NULL, FOREIGN KEY(asset_uuid, revision_digest) REFERENCES revisions(...))` — `library_store/schema.rs:34` |

**The second row is the one that indicts the method.** §7.2 is a section of this document,
and it names the relation I declared missing. **My search was for the mechanism I expected
— `is_selected`, "selection relation", "resolved projection" — and not for the thing that
does the job.** §11's rule that a measurement can be correct and still not be about the
claim applies to a *search* the same way: **three greps returned honest zeroes and the
conclusion drawn from them was false.** The stopping condition — enumerate outward until
the conclusion stops changing — was not met, and a fourth query against §7.2's own relation
list would have met it.

**So H-19 is rewritten, not deleted, and it is narrower: how DBV2 uses or replaces
`workspace_heads` — assessed BEFORE any new selector is proposed.** A second selector
alongside the governed one would be a **redundant tool, which Lean makes a defect**, and
revision 39 was one step from proposing exactly that.

**The covering-index concern is answered as to FEASIBILITY, and the evidence is the
INDEPENDENT REVIEW's SQLite fixture** — *attribution corrected in §12.44; this entry
originally credited it to the owner.* Joining on `asset_uuid` and `revision_digest`
**preserved the covering-index lookup on `footprint_meta`** and added a **separate lookup
on `workspace_heads`.** So 9N's plan assertion holds as written and **§4.4 does not need to
change** — revision 39 speculated that it might, which was speculation presented beside
measurements. **A query plan establishes feasibility; Rust-path performance remains
unmeasured** (§12.44).

**Two narrower questions the §7.2 assessment still owes:**

1. **Workspace/branch identity is absent; generation tracking is NOT. CORRECTED in
   §12.44 — this entry originally said the table declares "neither", conflating two
   separate questions with different answers.** Workspace/branch identity *is* genuinely
   absent (`asset_uuid` sole primary key, one head per asset), but **version-2 installation
   adds `workspace_heads.generation`** and the write transaction implements guard
   semantics. See §12.44 and H-19 for the corrected split. **9N is measurable either way.**
2. **`resolved_snapshots` is also unassessed in §7.2**, and the governed spec gives it
   *"digest PK; format/resolver version; closure digest; exact content refs"* — so it may
   already **be** the already-resolved projection 9N's timing clause contemplates. The
   assessment answers that rather than 9N presuming either way.

**The control is kept, with its population corrected.** The control asset is **one of the
13,658**, not an addition: two retained revisions, so the store holds **13,659
`footprint_meta` rows while `workspace_heads` selects 13,658**, and **only the historical
revision accounts for the extra row.** The pinned counts are counts of **selected**
identities and matches and do not change — which lets the failure signatures be stated
exactly: **an unrestricted enumeration returns 13,659 against a required 13,658, and an
unrestricted anchor returns 1,100 against a required 1,099**, since the current revision is
four-pad and outside the match set while the historical one is not.

**And "four-to-two" is corrected to two-to-four**, which is the direction the fixture
actually has: the asset's history runs **two-pad then four-pad.** *Minor as prose, but it
described the fixture backwards, and an implementer builds the fixture from the prose.*

**Revision 38's "caller's workspace head" stays withdrawn** — the relation's actual name
is used in its place now, which is what the phrase should have been.

**The pinned assertions are unchanged** — exactly **13,658** selected identities, exactly
**1,099** selected matches.

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.42.

### 12.44 Revision 41 — two questions I had merged into one, with different answers

**Owner-corrected, on a correction. Revision 40 fixed H-19's premise and introduced a
smaller error of the same kind.**

**1. "The Rust table declares neither" merged workspace identity with generation tracking.
They are separate, and only one is absent.**

| governed element | actual state |
|---|---|
| **workspace/branch identity** | **ABSENT.** `asset_uuid` is the sole primary key (`schema.rs:34`) — no explicit workspace or branch key, so the table holds **one head per asset, a single workspace** |
| **generation guard** | **PRESENT.** Version-2 installation adds it: `ALTER TABLE workspace_heads ADD COLUMN generation INTEGER NOT NULL DEFAULT 0`, backfilled from `store_metadata` (`schema_v2.rs:161-162`) |

**And the guard has working semantics, not just a column.** The write transaction **rejects
a stale expected store generation** (`v2/write.rs:64`) and **records the new generation on
each changed head** — `INSERT INTO workspace_heads VALUES(?1,?2,?3)` with `next` alongside
the asset and revision (`v2/write.rs:549`). **`workspace_transactions`** carries
`expected_generation` and `new_generation` (`schema_v2.rs:168`) — *corrected in revision
43; this entry originally named `library_transactions`, which is the V1 predecessor.*

**So the open question is narrower than "is there a guard": whether THESE semantics satisfy
the governed requirement** — a store-wide generation compared on entry and stamped per
changed head, against whatever the governed row's *"generation guard"* intends. **That is an
assessment with evidence on both sides, not a gap.** The workspace/branch question stays
open **separately**, because it has a different answer and could resolve the other way.

**How the error happened, since it is the same shape as revision 39's.** I read
`schema.rs:34` — the **version-1** table — saw two columns, and concluded the governed row's
two elements were both missing. **One read of one schema file, generalized to a claim about
the store.** The v2 installation path adds the column by `ALTER TABLE`, so **it is not
visible in the v1 `CREATE TABLE` at all.** Revision 39 searched for the wrong name;
revision 40 searched the wrong **version** — and both times a true observation supported a
false conclusion because the enumeration stopped early. *§11's stopping condition is the
rule I keep satisfying at the first plausible answer.*

**2. The covering-index result is the INDEPENDENT REVIEW's SQLite fixture, not the
owner's**, and §12.43's attribution is corrected along with H-19's and 9N's.

**More importantly: that fixture establishes FEASIBILITY, not performance.** It is a query
plan. **The Rust-path cost of all three workloads remains UNMEASURED** — the debt §5.2
records and condition 9N exists to discharge. *A plan showing a covering lookup tells you
the index CAN be used; it says nothing about what using it costs through the Rust path.
Reading it as a performance result would be the presence-versus-content confusion §11
names — the artifact is there, so the property is assumed.*

**What stands after three corrections to the same hole:** H-19 is an **assessment of a
relation that already governs**, with three enumerated questions — workspace/branch
identity (absent, open), generation semantics (present, assess sufficiency),
`resolved_snapshots` (may already be the resolved projection). **No new mechanism, no §4.4
change, and 9N measurable against the relation as it stands.**

**The control and the pinned assertions are untouched** — exactly **13,658** selected
identities, exactly **1,099** selected matches, the control asset one of the 13,658 with
only its historical revision adding a row.

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.43 **except** §12.43's two corrected
statements, which are marked in place.

### 12.45 Revision 42 — the benchmark rule moves to the register that enforces it

**Independent-review placement finding, accepted. The principle was right and recorded
where no one would meet it.**

**§12.41 stated it in a revision-history blockquote:** *"adding a database field solely to
reproduce a benchmark would let the benchmark dictate the redesign."* **A reader had to
already know it was there — which is precisely the "discoverable, not cited" failure §4.3
defines, committed by that section's own author.**

**And §11 would have been the wrong home too, which is the more useful half of the
finding.** All eleven §11 rules are about **measurement scope** — what a given number may
be claimed about. This one is about **schema authority** — what may add a column. Different
category, different reader, different moment.

**Its sibling is the basis vocabulary**, whose heading already reads *"the corpus has this
field is not one."* **"The benchmark needs this field" is the identical shape from a
different source**, so it is now **forbidden code B**, beside C, with the declined
`drilled` column as the worked example **at the code** — where it fires while someone is
assigning a basis to a new column, which prose cannot do.

**Two forbidden codes, one root, and the general form is not about import at all.** The
owner's rule was *"the data from the import is not forming the shape of the data."* Three
instances, three different sources:

| instance | what determined the shape |
|---|---|
| **V1** | the **importer** |
| **design record §3B** | the **corpus** — the defect this vocabulary corrects |
| **condition 9N** | a **benchmark**, had `drilled` been added |

**The unifying rule: nothing downstream of the schema gets to add to it.** W, S and E are
the legitimate bases precisely because each is **upstream** — a designer's workflow, a
published standard, an engine requirement.

**Worth recording about provenance: none of the three was caught by the session holding the
document.** The owner caught the first two; this one came from outside. *That is the
argument for the rule living at the column rather than in prose — the author of a document
is the reader least likely to meet a note they wrote.*

**Stated rather than assumed, and NOT claimed as clean: no pass has checked whether any
current §4.3 column rests on a benchmark basis.** H-17's audit examined W/S/E/C assignment,
and a benchmark basis would most plausibly have been recorded as **E** or left uncited, so
finding one needs a different pass than the one run. **Adding B to the register does not
establish that nothing already carries it.**

**Separately: §8 now opens by explaining why the hole count ROSE.** Seventeen at revision
33, **nineteen now**, across the same revisions that corrected conditions 9, 12, 16, 17 and
the handoff register. Each new hole was **concealed by a defect** — condition 9's *"full
corpus scale"* on an empty-store list hid both the missing population harness (H-18) and
the unasked revision-selection question (H-19). **A falling count during a correction pass
would have meant the corrections were cosmetic**, and a reader arriving at §8 cold should
not have to reconstruct that from the history. *(**That last claim is WITHDRAWN in revision
43** — a falling count implies nothing about whether work was cosmetic, and §8 now
distinguishes identifier statuses instead of narrating the count.)*

**Nothing operative changed in §9**, and the pinned assertions are untouched: exactly
**13,658** selected identities, exactly **1,099** selected matches.

**The commitments are unchanged and undemonstrated:** **13,145** picker-visible footprints
after reopen, net **+10,001**, and **15,001 active captured footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.44 **except** §12.41's relocated note,
marked in place.

### 12.46 Revision 43 — a hole that was never a decision, and a count that was never a count

**Owner-directed. Four bounded corrections, and two of them are the same mistake: treating
bookkeeping as substance.**

**1. H-18 was never an open decision. It is a qualification obligation.** Revisions 36–41
carried it as an owner scoping question — *"is the population harness DBV2 implementation
work or a separate unit"* — which **made a routine implementation-planning matter into a
gate on the specification**, and then reported it as one of the three things the owner was
holding. It is replaced in place by the obligation it always was:

> **9N must be demonstrated through the IMPLEMENTED NATIVE RUST PATH**, with a reproducible
> fixture of exactly **13,658** selected footprint identities, exactly **1,099** anchor
> matches, and the **retained older-revision control.** Fixture construction and work
> packaging belong to implementation planning.

**9N's status is UNMEASURED and it remains an outstanding test.** Nothing here measures
anything — *what changed is that the measurement is owed by qualification rather than
blocked by an undecided question.* **H-6 stays open** as a PM051 threshold derivation, so
conditions 8 and 10 still return no verdict, and **9D stays downstream** for the
converted-catalog comparison. *9N produces numbers; H-6 is what they are compared against.*
**This is a specification edit; no harness or importer implementation is requested or
performed.**

**2. H-17's clean bill was broader than its audit.** H-17 said *"none needs
re-derivation"* while §4.3 now records that the same audit **did not check for
benchmark-only rationales.** The conclusion is limited to what was established: the audit
tested **W / S / E / C** and found **no column whose only defensible basis is the corpus.**
Forbidden code **B post-dates it** (revision 42), and a benchmark basis would most
plausibly have been filed as **E** or left uncited — so the finding is **"no column is
corpus-only"**, not "no column needs re-derivation."

**And the padstack basis row overstated its own measurement.** Deduplication and process
queries are retained as the engine uses; the **771** figure is **distinct signatures across
56,225 assets measured with IDs IGNORED — sharing CANDIDATES.** It does **not** establish
that 771 assets could replace all 56,225, which would require confirming reference
behaviour. *The row previously read "56,225 assets reduce to 771 distinct", which states a
conclusion the measurement cannot support — and §5.3 already carried the candidate
qualification, so the basis row contradicted its own source.*

**3. §8's preamble was counting the wrong thing, and I wrote it last revision.** It read
the highest identifier as a tally of unresolved questions. **H-1…H-19 are IDENTIFIERS,
retained permanently so citations to them stay resolvable** — and the section already
contains **H-7 CLOSED** (the question was malformed) and **H-14 NARROWED** (reserved to
card edges and cut-outs, the general capability withdrawn). §8 now presents the four
statuses in use — open, narrowed, closed, resolved-as-a-question — and says to **read the
status on each row.**

**The claim that a falling count would imply cosmetic work is WITHDRAWN**, here and marked
at §12.45. It does not follow: **a count can fall because questions were genuinely answered,
because they were withdrawn as malformed, or because a miscategorised one was disposed of —
exactly what H-18 is.** Defending a rising count was as much a narrative about bookkeeping
as the misreading it was correcting.

**The manifest's cached "Seventeen holes open" is replaced by a reference to §8**, naming no
count — the third cached figure retired this way, after the split-condition count and the
group population. *The pattern is settled enough to state plainly: a number restated away
from where it is measured will drift, and the fix is always a pointer, never a fresher
number.*

**4. Two V2 citations named the V1 relation.** H-19 and §12.44 attributed
`expected_generation` / `new_generation` to **`library_transactions`** while citing
`schema_v2.rs:168`. The relation declared there is **`workspace_transactions`**, written by
the V2 writer (`v2/write.rs:583`); `library_transactions` is its V1 predecessor
(`writer.rs:386`). Both corrected; **other references to `library_transactions` are left
alone**, being about V1.

*Same root as §12.44's error: I read the V1 schema and carried a V1 name into a V2 claim.
Three revisions, three variants of reading one version of a two-version store.*

**Verified in the operative clauses, not only in the diff:** H-18 carries the obligation and
the unmeasured status with H-6 and 9D preserved; 9N's note no longer asserts a missing
facility; H-17's limitation and the padstack qualification are at their rows; §8 lists the
statuses; `workspace_transactions` appears at both citation sites. **Index re-checked: 36
native, 19 downstream, zero missing, zero stale. Governance gate: exit 0** — 596 specs
classified.

**The downstream commitments are preserved and their yield remains unverified:** **13,145**
picker-visible footprints after reopen, net **+10,001**, and **15,001 active captured
footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.45 **except** the two statements marked
in place at §12.44 and §12.45.

### 12.47 Revision 44 — reuse real data, and keep the benchmark away from the delivery claim

**Owner-directed, confirming H-18 stays closed and adding the requirement it was missing.**

**1. 9N is a REALISTIC, REPEATABLE performance test of the native DBV2 library, and
existing footprint data is REUSED in preference to synthesis.** The previous wording said
*"populated by native means"* with a *"named distribution"*, which read as licence to
generate rows and then argue them into realism. **Reused real footprint geometry and
metadata is realistic by construction.** Synthesis is the **fallback**, for whatever the
existing data cannot supply, and the measurement **says which rows came from where.**

**And "repeatable" is given operative content: the fixture is reconstructible and the run
can be re-measured and compared.** *A figure from a fixture nobody can rebuild is not a
performance test; it is an anecdote.* That is what the pinned counts are for.

**Fixture construction and work packaging belong to the IMPLEMENTATION TEAM.** The
condition fixes **what must be true of the fixture**, not how it is built — which is the
line H-18's closure drew, now stated where the fixture is specified rather than only at the
hole.

**2. The more consequential edit: 9N's 13,658 is a MEASUREMENT SCALE and is not evidence
for any population commitment.** The **>10,000 picker-visible gain is proven by the actual
import-and-reopen run and by nothing else** — **condition 1**, downstream, counting
**13,145 distinct footprints visible in the ordinary picker** after import and reopen.
*(**Attribution corrected in revision 45:** this entry originally cited "conditions 1 and
2". **Condition 2 is a separate requirement** — 15,001 active CAPTURED identities in the
store, which is not a visibility claim.)*

**This separation is stated at THREE sites** — condition 9N, condition 1, and H-18 —
because the confusion it prevents is structural rather than careless:

| number | what it is | what it proves |
|---|---|---|
| **13,658** | 9N's benchmark fixture scale | **nothing about availability** |
| **13,145** | picker-visible footprints after reopen | the availability floor, **by the run** |

**Two figures of near-identical magnitude for unrelated purposes, in one document.** A
reader meeting 13,658 in an acceptance condition and concluding the population target was
demonstrated would be making an entirely reasonable inference from a genuine measurement —
which is why the fix is to say so at every site rather than to rely on care. *Condition 1
now also names 9N specifically as the likeliest thing to be mistaken for it, and rules out
benchmark fixtures, projections and converter-acceptance counts as substitutes for the
run.*

**What this closes.** H-18 was a miscategorised owner question (§12.46); it is now a
qualification obligation **with a quality bar** — realistic, repeatable, real data
preferred — rather than merely a scale and a control. *The earlier version could have been
satisfied by 13,658 generated rows meeting the selectivity target, which would have
produced a number with no bearing on how the library behaves for a designer.*

**Unchanged and still outstanding:** **9N's status is UNMEASURED**; **H-6** holds the PM051
threshold derivation, so conditions 8 and 10 return no verdict; **9D** remains downstream
for the converted-catalog comparison; **H-19** is the `workspace_heads` assessment this
document owes.

**The downstream commitments are preserved and their yield remains unverified:** **13,145**
picker-visible footprints after reopen, net **+10,001**, and **15,001 active captured
footprint identities.**

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.46.

### 12.48 Revision 45 — three counts, three conditions, one attribution error

**Owner-directed. Revision 44 separated the benchmark from the delivery and then merged the
two deliveries into each other.**

**I attributed the picker-visible proof to "conditions 1 and 2".** It belongs to
**condition 1 alone.** Condition 2 is a **separate requirement with a different count in a
different state**, and §9.1's own rule — *three states reported separately and never added
together* — is the rule I broke by citing them as one proof.

| count | condition | state asserted |
|---|---|---|
| **13,145** distinct footprints, net **+10,001** | **1** | **visible in the ordinary picker** after import and reopen |
| **15,001** footprint identities | **2** | **active and CAPTURED in the store** — not a visibility claim |
| **13,658** selected identities | **9N** | **a benchmark fixture scale** — asserts nothing about either |

**Capture is not visibility.** An asset can be captured and not yet visible — which is
exactly why §9.1 reports the three states separately — so a proof citing both conditions
would let a capture surplus cover a visibility shortfall. *That is the same defect shape as
the through-hole reporting rule condition 1 already carries: a shortfall hiding inside a
surplus.*

**Corrected at all three sites** — condition 1, condition 9N, and H-18 — plus the §12.47
history entry marked in place. **Condition 1 now states that it is itself the proof** and
that it is **not interchangeable with condition 2**; 9N carries the three counts as a table
attributed per condition.

**And the numeric adjacency is worth stating once, because it is the mechanism:
13,658 sits BETWEEN 13,145 and 15,001.** A benchmark fixture scale lying between two
delivery commitments is mistakable for **either** of them, and revision 44 recorded that
risk while making a version of the error itself. *Separating a benchmark from a delivery is
not the same as keeping two deliveries apart, and I did the first and assumed it covered the
second.*

**H-18 stays closed**, and its obligation is unchanged: 9N as a realistic, repeatable
performance test through the implemented native Rust path, reusing existing footprint data
in preference to synthesis, with construction and packaging belonging to the implementation
team.

**Unchanged and still outstanding:** **9N is UNMEASURED**; **H-6** holds the PM051
threshold derivation, so conditions 8 and 10 return no verdict; **9D** is downstream for the
converted-catalog comparison; **H-19** is the `workspace_heads` assessment this document
owes.

**The downstream commitments are preserved, distinct, and their yield remains unverified:**
**13,145** picker-visible footprints after reopen under condition 1, net **+10,001**; and
**15,001** active captured footprint identities under condition 2.

**Unchanged:** §1.1, §1.2, §6.1, and §12.1–§12.47 **except** §12.47's corrected
attribution, marked in place.
