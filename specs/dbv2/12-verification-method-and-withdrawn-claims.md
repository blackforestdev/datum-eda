# DBV2 — Verification method, and claims withdrawn

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The verification method for this document's own figures, including the stopping condition, and the claims withdrawn during the design work that must NOT be reintroduced.
>
> **This document GOVERNS.** The method rules that bind every figure in every child — among them that a claim about an artifact's size, shape, existence or condition is a MEASUREMENT and not an estimate, and that a figure carries its unit, its predicate and its cohort. §11.1 is the authority for which claims are withdrawn.
>
> **This document MERELY CITES.** Children 06 and 09 (the figures the method grades).
>
> **Upstream.** The index's standing rules.
> **Downstream.** Every child.
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §11, §11.1 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 4615–4903 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

> ---
>
> **WITHDRAWING A MEASUREMENT IS NOT WITHDRAWING A MECHANISM** (PM068 clause 5, amended). §11.1's withdrawal of the "~20 shared padstacks" row withdrew **a measurement only**. It did **not** withdraw content-addressed shared padstack identity, which is live and specified in `docs/decisions/PRODUCT_MECHANICS_068_SHARED_PADSTACK_IDENTITY.md`. The per-pad-use override layer remains UNDECIDED. Reading that withdrawal as a prohibition on sharing is the error that cost this project the padstack collapse; §5.3 (child 06) left the mechanism unspecified in a table that reads as prohibition, and nothing downstream could fail a non-sharing build.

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

