# DBV2 — Revision history — revisions 1 through 26

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The append-only revision ledger for revisions 1 through 26, all dated 2026-11-25.
>
> **This document GOVERNS.** NOTHING. This is a HISTORICAL LEDGER. Where a revision entry and an operative child disagree, THE OPERATIVE CHILD GOVERNS and the entry is history. A correction recorded here is only in force if the operative text carries it.
>
> **This document MERELY CITES.** Every operative child it corrects.
>
> **Upstream.** The index.
> **Downstream.** Child 14 (revisions 27–45).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §12 head, §12.1–§12.29 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 4904–6460 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **THIS LEDGER IS INCOMPLETE AS A PROVENANCE RECORD, AND THE GAP IS MEASURED.** A
> reconciliation sweep of all 46 entries against the operative children found **zero
> stranded corrections** — no correction was recorded only here and lost — but it also
> found that **four commits changed operative text and recorded no revision entry at
> all**:
>
> | commit | what it changed |
> |---|---|
> | `affd31e4` | the workspace-claim scope rule, into §1 |
> | `c706ff43` | the governance status |
> | `d11fdb36` | the adopt-axis sweeps, recorded complete |
> | `243b4ea7` | removal of the URL count, its justification living in Revision 21's entry (§12.24) rather than its own |
>
> **Those four changes are live in operative text precisely because operative text
> governs** — which is the rule stated above, and these four are the reason it matters. A
> reader of this ledger should therefore not treat it as the complete list of what changed.
> Sweep record, including the extraction rule and its four instrument corrections:
> `.datum/scratch/dat-catalog-onboarding-requirements-9lr5/DBV2_LEDGER_RECONCILIATION_SWEEP.md`.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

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

