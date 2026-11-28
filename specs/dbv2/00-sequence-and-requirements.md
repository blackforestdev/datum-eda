# DBV2 — Sequence, execution order and the requirement register

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The design sequence (contents → data shape → architecture), the binding order of execution (specification → DBV2 implementation → import), and the DBV2-R1…R33 requirement register.
>
> **This document GOVERNS.** The binding order of execution and the requirement identifiers R1…R33 — this is the only authority for which identifiers exist and what each names.
>
> **This document MERELY CITES.** The substance behind each requirement, which lives in the contents, data-shape and acceptance children.
>
> **Upstream.** The index.
> **Downstream.** Every other child: each one answers to requirement identifiers defined here.
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §1–§2 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 145–257 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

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

