# DBV2 — Open holes, each with a named decider

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** Every open hole in DBV2, each with its named decider.
>
> **This document GOVERNS.** THIS CHILD IS THE ONLY AUTHORITY for which holes are open and who decides them. No other document's count is current — identifiers are retained permanently for traceability, so the highest identifier is NOT the number of unresolved questions.
>
> **This document MERELY CITES.** `SHARED_LIBRARY_ASSET_SPEC.md` §9.C C8 at H-2. Two holes gate promotion and are worth naming here: **H-6** — DBV2-R2's latency ceiling and throughput floor are UNDERIVED, and until they exist acceptance conditions 8 and 10 CANNOT PRODUCE A VERDICT, so the native sign-off list is incomplete by arithmetic rather than by omission; **H-2** — the symbol/unit wrapper collapse, worth 145 MB measured, which moves the C8 ownership split.
>
> **Upstream.** Every child that defers a question here.
> **Downstream.** Child 09 (conditions that cannot verdict until H-6); child 12 (method).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §8 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 2881–3153 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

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

