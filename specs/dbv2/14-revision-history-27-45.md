# DBV2 — Revision history — revisions 27 through 45

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The append-only revision ledger for revisions 27 through 45, dated 2026-11-27 onward.
>
> **This document GOVERNS.** NOTHING. This is a HISTORICAL LEDGER, under the same rule as child 13: where an entry and an operative child disagree, THE OPERATIVE CHILD GOVERNS.
>
> **This document MERELY CITES.** Every operative child it corrects.
>
> **Upstream.** Child 13 (revisions 1–26).
> **Downstream.** The operative children.
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §12.30–§12.48 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 6461–7849 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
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
