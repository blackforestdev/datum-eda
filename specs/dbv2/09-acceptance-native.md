# DBV2 — Acceptance — native conditions and sign-off

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** Population and usability, the designer workflows the schema exists to serve, performance/size/integrity, the contents and shape conditions, the NATIVE sign-off list runnable from an empty store (§9.4B), and the delegated checks whose handoff is PENDING with their population targets preserved (§9.4A).
>
> **This document GOVERNS.** The numbered acceptance conditions for the native lane. **§9.4B is the ONLY authority for the NATIVE set** — it is DERIVED from the numbered conditions, and no cached count is valid because conditions have been split twice.
>
> **This document MERELY CITES.** H-6 (child 08) for the thresholds conditions 8 and 10 grade against. Those two conditions are UNVERDICTABLE until H-6 is derived under PM051; a signature cannot supply a missing derivation.
>
> **Upstream.** Children 00, 04, 05, 06 (what is being graded).
> **Downstream.** Child 10 (the import lane, deliberately separate); child 12 (how figures here were verified).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §9 head, §9.1–§9.4A of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 3154–4022 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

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

