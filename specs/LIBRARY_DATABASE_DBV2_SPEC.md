# Library Database DBV2 — specification

> **THIS DOCUMENT IS NOW AN INDEX.** The specification was decomposed on 2026-11-28
> from one 7,849-line file into **fifteen bounded child documents** under
> [`specs/dbv2/`](dbv2/), recorded in
> [`PRODUCT_MECHANICS_069`](../docs/decisions/PRODUCT_MECHANICS_069_DBV2_SPECIFICATION_DECOMPOSITION.md).
> **The split was MOVE-ONLY: every line transferred byte-faithfully and nothing was
> reworded.** Section numbers inside the children are the ORIGINAL numbers, deliberately
> unrenumbered, so every existing citation — `§4.12`, `§5.3`, `§9.4B`, `§11.1`, `H-2` —
> still resolves. This path remains the canonical entry point; citations to it land here
> and are routed onward by the map below.

## Standing rules — read these before any child

**1. A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
normative home. A citation into another document binds nothing where it is cited. Each
child's header block declares what that child *governs* and what it *merely cites*, and
the distinction is load-bearing: **the DBV2 salvage happened because §5.3 attributed the
shared-padstack mechanism to governed `§9.C C6`, a payload-composition contract that
carries no reuse rule.** The real sharing architecture is `C7`, which the pre-split
specification never cites for it anywhere. A citation is a pointer, never a delegation.

**2. WITHDRAWING A MEASUREMENT IS NOT WITHDRAWING A MECHANISM.** *A correction that
withdraws a measurement MUST state, in the same edit, where the mechanism now lives.*
Both halves of this project's corrections discipline were applied correctly and produced
opposite outcomes: **DBV2-R15** re-measured, found the claimed 228× was a composite index,
narrowed it to 16.7× — **and said where the mechanism now lived**, so it shipped. **C6**
correctly withdrew a similarity measurement — **and left the mechanism unspecified**, in a
table that reads as prohibition. The mechanism never reached the build and the library
shipped at 3.8 GB against a 700 MB design goal. See child 12 (§11.1) for the withdrawn
claims and what each withdrawal did *not* withdraw.

**3. A MECHANISM WITH NO ACCEPTANCE CONDITION CANNOT FAIL.** §5.3's padstack row stated no
expected saving and defined no condition, so no build could fail for ignoring it. A child
that specifies a mechanism and states no condition for it has not finished.

**4. THE LEDGER IS HISTORY, THE OPERATIVE CHILD GOVERNS.** Children 13 and 14 are the
append-only revision ledger. Where a revision entry and an operative child disagree, the
operative child governs. **A correction recorded in the ledger is only in force if the
operative text carries it.**

## The children

| # | document | normative scope | orig. §§ | lines |
|---|---|---|---|---|
| 00 | [Sequence, execution order and the requirement register](dbv2/00-sequence-and-requirements.md) | The design sequence, the binding order specification → implementation → import, and the DBV2-R1…R33 register. **Only authority for which requirement identifiers exist.** | §1–§2 | 113 |
| 01 | [Stage one — asset classes and generic assets](dbv2/01-contents-asset-classes.md) | A component as seven separable element classes; generic assets share one drawing and never share electrical identity; non-component assets are first-class (R26). | §3.1–§3.3 | 229 |
| 02 | [Stage one — keepouts, adhesive and layer identity](dbv2/02-contents-geometry-and-process.md) | Keepouts as DRC-informing geometry with courtyard DERIVED; adhesive as a typed process feature (R30/R31/R32); layer identity as Datum's own (R29). | §3.4–§3.6 | 619 |
| 03 | [Stage one — simulation, 3D, field loss, fabrication and panelization](dbv2/03-contents-remaining-classes.md) | Simulation as a required class absent from v1; 3D as asset data; silent field loss on ACCEPTED footprints; fabrication constraints as structured data; panelization excluded (R33). | §3.7–§3.11 | 313 |
| 04 | [Stage two — the envelope, identity and the typed tables](dbv2/04-data-shape-envelope-and-tables.md) | One envelope whose kinds differ only in queryable columns (R7); identity (R8/R9/R10); the typed per-kind tables, index shape, parametric, purchasing, revision, mutability, projections, annotations and the one triage record. | §4.1–§4.11 | 854 |
| 05 | [Stage two — padstack shape and the board-profile question](dbv2/05-data-shape-padstack-and-board-profile.md) | **The four padstack decisions the current type cannot express** — the salvage epicenter — and the RESERVED board-profile contribution question. | §4.12–§4.13 | 320 |
| 06 | [Measured basis for the shape](dbv2/06-measured-basis.md) | The measured problem, query cost decomposed, and each size reduction with its measured basis. **Governs nothing; it is the measurement record.** Carries §5.3 and its recorded defect. | §5 | 149 |
| 07 | [Retention, provenance, and stage three — storage mechanisms](dbv2/07-retention-and-storage-mechanisms.md) | Three decided retention lanes; superseded source keys in the shipped inventory; the retain/change/replace verdicts, and what is NOT yet assessed. | §6–§7 | 139 |
| 08 | [Open holes, each with a named decider](dbv2/08-open-holes.md) | **Only authority for which holes are open and who decides them.** Includes H-6 (R2's underived budgets, which make conditions 8 and 10 unverdictable) and H-2 (the 145 MB wrapper collapse). | §8 | 273 |
| 09 | [Acceptance — native conditions and sign-off](dbv2/09-acceptance-native.md) | Population, usability, designer workflows, performance/size/integrity, contents and shape conditions. **§9.4B is the only authority for the NATIVE set**; no cached count is valid. | §9.1–§9.4A | 869 |
| 10 | [Acceptance — conditions on the reshaped import](dbv2/10-acceptance-import.md) | The import-lane conditions. The native/import boundary runs through the conditions themselves, so an import condition never satisfies a native one. | §9.5 | 541 |
| 11 | [What this specification does not cover](dbv2/11-scope-exclusions.md) | The outer boundary. An absence recorded there is a DECISION, not a gap to fill by inference. | §10 | 51 |
| 12 | [Verification method, and claims withdrawn](dbv2/12-verification-method-and-withdrawn-claims.md) | The method binding every figure in every child, the stopping condition, and §11.1's withdrawn claims — **with what each withdrawal did not withdraw.** | §11, §11.1 | 289 |
| 13 | [Revision history — revisions 1 through 26](dbv2/13-revision-history-1-26.md) | Append-only ledger, all dated 2026-11-25. **Historical; governs nothing.** | §12.1–§12.29 | 1,557 |
| 14 | [Revision history — revisions 27 through 45](dbv2/14-revision-history-27-45.md) | Append-only ledger, 2026-11-27 onward. **Historical; governs nothing.** | §12.30–§12.48 | 1,389 |

**Line accounting: 144 (front matter, below) + 7,705 (children) = 7,849** — the pre-split
file at commit `81a9afaf`, every line homed exactly once. The children's bodies reassemble
to lines 145–7,849 of that file byte-for-byte; verified with `cmp`, exit code read.

## Where to start, by task

- **Implementing shared padstacks / content addressing** → child **05**, then child **12**'s
  withdrawn-claims warning, then `PRODUCT_MECHANICS_068`. **Do not start from child 06's
  §5.3** — it misattributes the mechanism.
- **Adding or changing a column** → child **04**. Every column states a **W** (designer
  workflow), **S** (published standard) or **E** (engine requirement) basis. **"The corpus
  has this field" (C) and "a benchmark needs it" (B) are FORBIDDEN bases.**
- **Grading a candidate** → child **09** for native, child **10** for import. Check child
  **08** first: conditions 8 and 10 cannot produce a verdict until H-6 is derived.
- **Asking whether something is decided** → child **08**. It is the only current authority.
- **Checking a figure** → child **12** for the method, then the child that states it. A
  claim about an artifact's size, shape, existence or condition is a **measurement**.

## The front-matter revision index: a defect recorded, then fixed

**At the split the revision index was STALE BY 18 REVISIONS** — 26 `**Revision N:**`
lines ending at **Revision 27**, against **46** revision subsections in the ledger children
ending at **Revision 45**. Measured by count, not estimated.

This document had already corrected this exact defect once: child 14 contains **§12.36,
"Revision 33 — the index was stale."** It re-acquired it within twelve revisions. **That is
the strongest argument for this decomposition that exists** — a hand-maintained index
inside a 7,849-line file goes stale faster than anyone re-reads the file.

**FIXED.** The eighteen missing lines (Revisions 28–45) were added in the commit
immediately following the move-only split, which could not carry them because a corrected
index is normative editing. Verified by the two properties that detect staleness:
**the index and the ledger children now list the same 45 revisions, and the highest
number matches at 45** — zero missing in either direction. Each added line's date is
**measured** from the commit that introduced that revision's §12 subsection, not inferred
from position: Revisions 28–38 landed 2026-11-25 and Revisions 39–45 landed 2026-11-26.

> **EVERY DATE IN THIS INDEX IS NOW VERIFIED AGAINST ITS INTRODUCING COMMIT.** All 45
> revisions were checked by locating the commit that introduced that revision's §12
> subsection and comparing its author date to the claim here. **44 matched; one did not.**
> The `**Revision 27:**` line claimed **2026-11-27**, but §12.30 was introduced in commit
> `6eb300ac` on **2026-11-25** — two days earlier than claimed, and earlier than the
> eighteen revisions that follow it. **Corrected to 2026-11-25.** The date was wrong, not
> the ordering. Revision 11's entry (§12.14, `b56a3d7c`) carries no revision number in its
> heading and was verified by section instead. No other date in this index is unverified.

---

## Front matter, carried from the pre-split specification

*Transferred unchanged from lines 2–144 at commit `81a9afaf`, except that the revision
index was completed with Revisions 28–45 in the commit following the split, as recorded
above. Where it says "this document", it means the specification as a whole — now this
index plus its fifteen children.*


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
**Revision 27:** 2026-11-25 (owner: the resolver-merge instruction withdrawn as
contradicting §3.11; native and import acceptance split into two ordered stages; the
search test given a named must-appear and must-exclude result; eligibility separated from
preference rank, §12.30).
**Revision 28:** 2026-11-25 (five owner findings, two of them conditions that contradicted each other, §12.31).
**Revision 29:** 2026-11-25 (the native/catalog boundary drawn through the conditions themselves, §12.32).
**Revision 30:** 2026-11-25 (native sign-off becomes possible, and a double subtraction, §12.33).
**Revision 31:** 2026-11-25 (the native list becomes executable, §12.34).
**Revision 32:** 2026-11-25 (the last four native/corpus leaks, and a native test for R33, §12.35).
**Revision 33:** 2026-11-25 (the index was stale, and a first-refusal count had become a population, §12.36).
**Revision 34:** 2026-11-25 (consistency pass, and one dependency closed from outside, §12.37).
**Revision 35:** 2026-11-25 (two stale statements the previous pass left behind, §12.38).
**Revision 36:** 2026-11-25 (the marker sweep proved coverage, not correctness, §12.39).
**Revision 37:** 2026-11-25 (the edited tests, read as an implementer would run them, §12.40).
**Revision 38:** 2026-11-25 (the benchmark does not get to shape the schema, §12.41).
**Revision 39:** 2026-11-26 (the queries were reading revisions the workspace never selected, §12.42).
**Revision 40:** 2026-11-26 (H-19's premise was false; the selector already exists, §12.43).
**Revision 41:** 2026-11-26 (two questions I had merged into one, with different answers, §12.44).
**Revision 42:** 2026-11-26 (the benchmark rule moves to the register that enforces it, §12.45).
**Revision 43:** 2026-11-26 (a hole that was never a decision, and a count that was never a count, §12.46).
**Revision 44:** 2026-11-26 (reuse real data, and keep the benchmark away from the delivery claim, §12.47).
**Revision 45:** 2026-11-26 (three counts, three conditions, one attribution error, §12.48).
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

