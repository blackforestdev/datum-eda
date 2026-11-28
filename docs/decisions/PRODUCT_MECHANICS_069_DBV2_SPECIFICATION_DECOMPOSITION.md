# Product Mechanics 069: DBV2 specification decomposition

Status: owner-directed, 2026-11-28; enacted under the overnight DBV2 salvage grant routed
by the standing project manager. **Owner confirmation flagged** — directed verbally in
session and enacted the same night, like `PRODUCT_MECHANICS_068`; the owner's words are
quoted below verbatim and this record stands to be confirmed or corrected.
Task: `dat-catalog-onboarding-requirements-9lr5`.

## Disposition

The owner directs that the DBV2 specification be decomposed:

> "We need to decompose the the dbv2 specification in a very organized linked format for
> more managable consumpion by the code agents."

and, on urgency:

> "its causing major issue being this long and should have been done from the benining."

`specs/LIBRARY_DATABASE_DBV2_SPEC.md` was 7,849 lines in one file. It is decomposed into
**fifteen bounded child documents** under `specs/dbv2/`, with the original path retained
as the **canonical index**: a reader's map listing every child with its scope sentence and
link, so every existing citation to that path still resolves and is routed onward.

**The decomposition is MOVE-ONLY.** Every line transferred byte-faithfully; **no normative
rewording was performed.** Section numbers inside the children are the ORIGINAL numbers,
deliberately unrenumbered, so a citation of the form `§4.12`, `§5.3`, `§9.4B`, `§11.1` or
`H-2` still resolves — it resolves inside a child. Verified with `cmp` and the exit code
read: the children's bodies concatenated in order are byte-for-byte identical to lines
145–7,849 of the pre-split file at commit `81a9afaf`, and each child's transferred body is
byte-for-byte identical to its own source range. Line accounting closes exactly — 144
lines of front matter to the index plus 7,705 lines across the children equals 7,849, each
line homed once.

**This decision changes no requirement, no condition, no threshold and no classification.**
It is a structural change to how the specification is read.

## Why, and the defect it is structural insurance against

The DBV2 database shipped at 3.8 GB against a 700 MB design goal, with **282,596 padstacks
of 3,929 distinct contents** — 81.8% of all asset records. The shared-padstack mechanism
that was to prevent this was designed, measured and agreed, and never reached the build.

The mechanism was lost at a citation. §5.3 attributed padstack reuse to governed
`SHARED_LIBRARY_ASSET_SPEC.md` **§9.C C6**, which is a payload-composition contract
**carrying no reuse rule.** The actual sharing architecture is **C7** — `padstack_ref`
plus the clause that overrides do not mutate the referenced padstack — and **C7 is never
cited for it anywhere in the pre-split specification.** §5.3 stated no expected saving for
that row and defined **no acceptance condition**, so no build could fail for ignoring it.

Two standing rules follow, recorded in the index and in every child's header block:

**1. A cross-reference never carries normativity.** Every mechanism has exactly one
normative home. A citation into another document binds nothing where it is cited. Each
child's header now declares, separately and explicitly, what that child **governs** and
what it **merely cites**.

**2. Withdrawing a measurement is not withdrawing a mechanism.** A correction that
withdraws a measurement MUST state, in the same edit, where the mechanism now lives. This
project applied its corrections discipline correctly twice with opposite outcomes:
**DBV2-R15** re-measured, found the claimed 228× was a composite index, narrowed it to
16.7× **and said where the mechanism now lived** — it shipped. **C6** correctly withdrew a
similarity measurement **and left the mechanism unspecified**, in a table that reads as
prohibition. Both corrections were right as corrections. Only one kept its mechanism.

Per `PRODUCT_MECHANICS_068` clause 5 as amended, the clarification rides this change:
**§11.1's withdrawal of the "~20 shared padstacks" row withdrew a MEASUREMENT only.** It
did not withdraw content-addressed shared padstack identity, which is live and specified in
`PRODUCT_MECHANICS_068`. **The per-pad-use override layer remains UNDECIDED.** That text is
carried in the header of the child receiving §11.1.

Neither the misattribution nor any other substantive defect is corrected here. Move-only
discipline forbids it; corrections are numbered decisions, not moves. What the split
contributes is that the misattribution now sits in a **149-line** child whose authority
block states that C6 carries no reuse rule and that the architecture is C7 — and the same
warning sits in child 05's header, which is where an implementer actually starts.

## The children

Every child's header block declares: its normative scope in one sentence; what it governs;
what it merely cites; upstream and downstream links; classification and roadmap placement;
and its provenance as an exact line range at commit `81a9afaf`.

| # | document | original §§ | lines |
|---|---|---|---|
| 00 | `specs/dbv2/00-sequence-and-requirements.md` | §1–§2 | 113 |
| 01 | `specs/dbv2/01-contents-asset-classes.md` | §3.1–§3.3 | 229 |
| 02 | `specs/dbv2/02-contents-geometry-and-process.md` | §3.4–§3.6 | 619 |
| 03 | `specs/dbv2/03-contents-remaining-classes.md` | §3.7–§3.11 | 313 |
| 04 | `specs/dbv2/04-data-shape-envelope-and-tables.md` | §4.1–§4.11 | 854 |
| 05 | `specs/dbv2/05-data-shape-padstack-and-board-profile.md` | §4.12–§4.13 | 320 |
| 06 | `specs/dbv2/06-measured-basis.md` | §5 | 149 |
| 07 | `specs/dbv2/07-retention-and-storage-mechanisms.md` | §6–§7 | 139 |
| 08 | `specs/dbv2/08-open-holes.md` | §8 | 273 |
| 09 | `specs/dbv2/09-acceptance-native.md` | §9.1–§9.4A | 869 |
| 10 | `specs/dbv2/10-acceptance-import.md` | §9.5 | 541 |
| 11 | `specs/dbv2/11-scope-exclusions.md` | §10 | 51 |
| 12 | `specs/dbv2/12-verification-method-and-withdrawn-claims.md` | §11, §11.1 | 289 |
| 13 | `specs/dbv2/13-revision-history-1-26.md` | §12.1–§12.29 | 1,557 |
| 14 | `specs/dbv2/14-revision-history-27-45.md` | §12.30–§12.48 | 1,389 |

Three cut choices are deliberate and recorded so they can be overruled rather than
rediscovered. **§4.12–§4.13 is its own child (05)** because §4.12 is the padstack decision
set the shared-identity work implements against; it becomes a bounded document for the
salvage epicenter instead of page 854 of a 1,174-line chapter. **§9.5 is split from §9
(child 10)** because the native/import boundary is already drawn through the conditions
themselves by Revision 29, so an import condition never satisfies a native one. **§12 is
split at a real boundary, not an arbitrary one** — revisions 1 through 26 are all dated
2026-11-25 and Revision 27 opens 2026-11-27. Children 13 and 14 remain the largest at
1,557 and 1,389 lines, kept that size deliberately: a revision ledger is searched, not read
front to back, and a finer cut would be arbitrary.

Children 13 and 14 **govern nothing.** Their header blocks state the rule: where a revision
entry and an operative child disagree, **the operative child governs and the entry is
history.** A correction recorded in the ledger is only in force if the operative text
carries it.

**That declaration has a failure mode of its own, and it is guarded rather than left
open.** If any ratified correction was ever recorded ONLY in a revision entry and never
folded into operative text, the rule silently demotes it from binding to history. **The
declaration is in force and the guard is PENDING:** a ledger-versus-operative
reconciliation sweep classifies every revision entry in children 13 and 14 as
carried-by-operative-text or lists it as a stranded-correction finding, with zero entries
left unclassified, and each stranded correction is a finding routed to the project manager
rather than a silent casualty. This follows the rule the salvage itself produced — **when a
change removes a property that made an existing operation safe, the guard ships with the
change** — and the sweep is the guard for this one.

## Governance, and three bar defects found and resolved before landing

**Classification.** Every child inherits the parent's `pending` — DRAFT, unratified,
**authorizing no implementation.** A split cannot change a classification, and this one
does not. **Roadmap placement: none**, still an open promotion requirement.

**The governance gate would have passed vacuously, and was fixed rather than banked.**
`specs/spec_governance_manifest.json`'s `enforced_globs` carried `specs/*.md`, which is
**non-recursive**, and the enforced-glob loop calls `glob.glob` without `recursive=True`.
`specs/dbv2/*.md` was therefore **never swept**: all fifteen children would have been
unclassified while the gate reported green — a check true by construction, shipping fifteen
orphan normative documents past a doctrine that forbids orphans. `specs/dbv2/*.md` is added
to `enforced_globs` with a manifest row per child, so the gate can see what this change
ships. This is the only edit made to that manifest.

**Evidence traceability: the stated bar was unproducible and was replaced, not deferred.**
The DBV2 specification has **no ETM rows at all** — `grep -ic dbv2` over the manifest
returns 0 — consistent with its own header naming an ETM route as an unmet promotion
requirement. There was no route to reconcile. Separately,
`check_evidence_traceability.py` was **already red at HEAD, exit=1**, on three routes with
nothing to do with DBV2: `visual-truth-file-lane-governance`, `gui-performance-recovery`
and `feature-delivery-management`, each reporting a stale review. Making that gate green
would mean re-digesting three other sessions' routes, which is sweeping peers' files. Per
the controlling acceptance-bar rule an unproducible requirement is a defect in the bar, to
be cut or routed and never deferred; the project manager accepted the replacement: **ETM no
worse than the pinned HEAD baseline (exit=1, same three routes), and DBV2's absence of ETM
rows recorded here as an open promotion item.** It is recorded: **an evidence-traceability
route with roadmap placement remains required for promotion to `governed`, and this split
does not supply it.**

**Decision number 067 is reserved in writing and was not taken.** `docs/decisions/` tops
out at 066 and 068 exists, so 067 appears free. It is not:
`specs/LAYER_IDENTITY_REMAP_SPEC.md`'s manifest remediation field requires *"a numbered
decision record (PRODUCT_MECHANICS_067 or later)"* for the typed layer-function vocabulary
under DBV2-R29, and 067 is referenced in the tracker and the governance manifest. This
record is **069**. Recorded here so the next "next free number" does not collide either.

## Known defect carried unfixed, with its follow-up fixed

**The front-matter revision index is stale by 18 revisions**: 26 `**Revision N:**` lines
ending at Revision 27, against **46** revision subsections in the ledger children ending at
**Revision 45**. Measured by count, not estimated.

The pre-split file had already corrected this exact defect once — **§12.36 is titled
"Revision 33 — the index was stale"** — and re-acquired it within twelve revisions. **This
is the decomposition's own strongest justification:** a hand-maintained index inside a
7,849-line file goes stale faster than anyone re-reads the file.

It is carried **unfixed** here because a corrected index is normative editing and this
change is move-only. The project manager authorized the fix as the **immediately following
commit**, sole content the missing revision lines, trivially reviewable against the ledger.
Done-statement: *the revision index in the DBV2 index document lists every revision present
in the ledger children, verified by count and highest number.*

## What this decision does not do

It ratifies no requirement, supplies no threshold, derives no budget and promotes no
document. **DBV2 remains `pending` and authorizes no implementation.** H-6 is still
underived, so acceptance conditions 8 and 10 still cannot produce a pass/fail verdict and
the native sign-off list is still incomplete by arithmetic rather than by omission. H-2,
H-14 and H-17 remain open with their named deciders. The process-basis values that block
component placement are untouched and remain an owner decision. Import tooling remains
frozen under `PRODUCT_MECHANICS_011`.

The citation map for the split is
`.datum/scratch/dat-catalog-onboarding-requirements-9lr5/DBV2_CITATION_MAP.md`, which
records every known citation into the pre-split file with its new home, including the four
raw-line references in the tracker that a line-based citation cannot survive. Those bead
notes are not rewritten here: notes are append-only and the tracker JSONL is not this
session's to commit.
