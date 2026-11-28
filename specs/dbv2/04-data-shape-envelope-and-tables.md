# DBV2 — Stage two — the envelope, identity and the typed tables

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** One storage envelope whose kinds differ only in queryable columns (DBV2-R7), element identity (R8/R9/R10), the typed per-kind metadata tables, index shape as schema, parametric values, purchasing and commercial data, revision and instance deltas, the imported-immutable/authored-mutable boundary, projections and plasticity, annotation objects, and one per-asset validation and triage record.
>
> **This document GOVERNS.** The schema shape, and every column's stated W/S/E basis — "the corpus has this field" (C) and "a benchmark needs it" (B) are FORBIDDEN bases here.
>
> **This document MERELY CITES.** The §4.3 F/S/T tier assignments are an OPEN owner review (H-17, child 08); they are stated here but not settled here.
>
> **Upstream.** Child 00 (R7/R8/R9/R10/R12…R23); child 01 (the classes).
> **Downstream.** Child 05 (padstack shape); child 06 (the measured basis for this shape); child 09 (the conditions that grade it).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §4 head, §4.1–§4.11 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 1419–2272 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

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

