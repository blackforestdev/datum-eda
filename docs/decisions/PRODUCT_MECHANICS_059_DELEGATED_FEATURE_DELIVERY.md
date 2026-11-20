# Product Mechanics 059: Delegated feature delivery

Status: owner-ratified redesign, 2026-11-20. This prospectively supersedes all
prior PM059 text and **takes effect only in the migration change that creates
the retained-receipts appendix
(`PRODUCT_MECHANICS_059_RETAINED_RECEIPTS.md`) with the existing appointment
records and receipts byte-for-byte and re-points every Frontier witness
resolving into this document**; until that change lands, the prior text
governs. A task granted before that change lands
closes under the text it was granted under. Historical receipts, appointments
and dated dispositions keep their original actors and effect; they are
relocated, not revoked (see Records). Supporting evidence:
`research/process-quality/FEATURE_DELIVERY_WORKFLOW_CORRECTION.md`.

## Purpose

This policy delivers the owner's 80/20 operating rhythm — at least 80% of
effort on designer-usable product work — with closure trustworthy enough that
the owner is never the QA backstop. Its success measure is **first-pass
yield**: the share of closed tasks needing no later owner correction, judged
from existing records — an escaped-defect record names the task that shipped
it, and no yield tooling, ledger or new accounting framework is built. Repair
of an escaped defect is charged as rework against its feature, never as
ordinary chore work. The owner's standing Toyota-style waste-reduction
direction continues: remove repeated reads, waiting, duplicate approvals and
rework as they obstruct delivery, bounded within the existing overhead limit;
CLAUDE.md's prohibition on padding, splitting or relabeling work to move a
ratio applies to every measure here.

**Amendment discipline.** This document defines the delivery loop; it does not
enforce it. The strike bound, closure finality and lane ownership are enforced
mechanically by the staged commit checks, and grind visibility belongs to the
runtime watchdog. An agent incident is answered in that enforcement or
watchdog layer, or by a recorded disposition — never by amending this
document. This text changes only when the owner changes the loop's design.

## The delivery loop

Every routine unit of work follows one loop with five steps and one record.
**Any change to shipped product code is a routine unit under this loop,
whatever its label**; read-only audits and non-product maintenance keep their
separately granted scope.

1. **Grant.** The owner or the verified standing project manager authorizes a
   bounded task in one existing task record: scope, named implementer,
   nonconflicting files, and a **done statement** — one or two sentences of
   designer-visible behavior, fixed before work starts and never extensible
   from inside the work. The grant **pins the demonstration surface** in the
   done statement: a behavior reachable from the GUI demonstrates on the GUI;
   a CLI/MCP-only behavior demonstrates on that surface. The granter confirms
   at grant time that the statement is demonstrable with existing surfaces and
   isolated envelopes; an undemonstrable statement is a defect in the grant,
   corrected before work starts. A change that alters designer-visible
   appearance also **pins the visual states to capture**. A done statement
   whose target takes several steps to reach also **pins the ordinary starting
   state** (application launch, or a governed fixture project opened through
   the ordinary path).

   A grant for a **new feature** (not a fix) additionally carries two
   anchoring sentences: the designer task it serves, stated in ordinary
   electronics-design terms a working engineer would recognize; and the
   **field convention it follows** — how an established tool (KiCad, Altium,
   Fusion, or an equally familiar system) shapes this capability — or the
   explicit product reason Datum deviates. A feature that cannot be anchored
   this way is an unresolved product question: research it under the existing
   doctrine or route one sentence to the owner; do not invent a mechanism. A
   new persistent format, exchange surface or product-visible mechanism class
   is an `owner_only` decision regardless of any standing appointment.

   A **behavior-preserving change** (lint, comment, test repair,
   decomposition ratchet — no designer-visible delta) takes the done statement
   "no designer-visible behavior changes; <named checks> pass"; its
   demonstration is those checks' recorded pass, and it still receives the one
   review. Any change that can alter designer-visible behavior takes the full
   loop; a granter who is also the implementer resolves doubt in favor of the
   full loop. **The reviewer may reject a behavior-preserving classification
   or a surface pin that understates the behavior; the rejection is a review
   FAIL, and the task re-enters the loop with a corrected grant.**
2. **Build.** The implementer claims the task and implements through canonical
   mutation paths, running focused checks for the changed behavior and its
   affected safety boundaries while iterating. Routine engineering choices do
   not restart planning. Surfaced defects, improvements and debt are captured
   in the task record as found.
3. **Demonstrate.** The **candidate** is the implementation commit, or exact
   tree, the shipped binary is built from; evidence and task-record additions
   on top of it do not change the candidate. The implementer records **one run
   of the done statement on the pinned surface**: the candidate, the launch
   command of the binary built from that candidate, the performing actor, and
   the observed behavior — an isolated-compositor drive for GUI behavior, a
   CLI/MCP transcript where that is the pinned surface. An inert shell,
   fixture or test-only change does not deliver the operation it represents,
   and a unit-test or in-process harness output is not a demonstration. A
   demonstration of pinned visual states includes their captures, taken in the
   isolated envelope and inspected by the implementer before submission. **The
   demonstration reaches the target through the ordinary designer path from
   the pinned starting state, traversing every prerequisite step as a designer
   would**; injected state, test hooks and pre-baked sessions do not
   substitute for the approach path, and a prerequisite step failing during
   the approach is a failed demonstration. Every
   submitted demonstration, passing or failing, is linked from the task
   record. A change to the candidate invalidates the demonstration — only the
   demonstration, no other evidence — until it is recaptured at the new
   candidate. If the pinned surface cannot be demonstrated in an isolated
   envelope (infrastructure down, rasterizer unusable), the implementer routes
   the task to the project manager immediately for disposition — defer with a
   named infrastructure dependency, or re-pin the surface at the grant level —
   and never substitutes a cheaper surface or waives the demonstration.
4. **Review.** One independent review covers the exact candidate and its
   demonstration. The reviewer is a distinct actor, never the implementer or a
   manager who materially designed the candidate. The reviewer judges whether
   the demonstration actually exhibits the done statement end-to-end on the
   pinned surface, from the pinned starting state along the ordinary approach
   path; that judgment is within scope by definition, and a
   demonstration the reviewer cannot replay, or whose provenance against the
   candidate it cannot verify, fails. Review scope is the done statement
   **plus the standing floor, always in scope**: the changed code's canonical
   mutation and journal route, persistence and reopen, data integrity,
   undo/redo of the changed operation, no regression of previously
   demonstrated behavior on the touched surface, and **no crash, hang or data
   loss on the ordinary paths the change touches, on any surface the changed
   shared code serves**. "No added criteria" constrains new feature
   expectations only. For pinned visual states, the reviewer adjudicates the
   captures against the owning visual authority — the governed prototype,
   rendering contract or owner-approved golden — as a binary matches/does-not
   judgment. **The reviewer, not the implementer, classifies every
   surfaced item** as in-scope (repair before closure) or out-of-scope (new
   task record). An unchanged candidate is not re-reviewed; a changed
   candidate is reviewed on its affected delta, reusing unaffected proof.
5. **Close.** Demonstration passed and review passed ⇒ **the task closes
   immediately and its claim releases.** Reviewer-classified out-of-scope
   items become new task records and never hold this task open; closure is the
   cheap, default outcome of success. A defect record that breaks a previously
   demonstrated done statement outranks new feature grants touching the same
   surface when the manager schedules work; other defect records are scheduled
   normally with a one-line manager deferral.

Land implementation, demonstration pointer, review receipt and task updates
together; no standalone claim commit, and never a commit manufactured merely
to obtain another commit's hash. No child Frontier item, lease, completion
graph, availability packet or qualification campaign exists for a routine
task.

## Bounded failure

- A **failure** is a submitted candidate whose demonstration fails or whose
  review returns FAIL. Iteration inside Build before submission is not a
  counted failure; every submitted demonstration is linked. A **repair
  cycle** is exactly one new candidate-plus-demonstration pair. **Two failures
  on a task route it to the project manager automatically**; further
  correction iterations are not authorized.
- The manager's dispositions are: **shrink** the done statement — the shrunken
  statement appends beside the original with the disposition inline, never
  replacing it; **re-pin or defer** for a demonstrated infrastructure failure;
  **reassign** — the failure count and appended history travel with the task,
  and a regrant of substantially the same behavior inherits them; or **one
  sentence to the owner**. On a task the manager implemented or materially
  designed, a shrink, re-pin or defer routes to the owner in one sentence.
  **A second disposition on the same task routes to the owner.** "This cannot
  be met as written" is a required escalation, never a failure.
- Neither demonstration nor review grades continuously or by score. Visual
  evidence is adjudicated by the reviewer, or the owner, against the done
  statement; machine pixel comparison serves regression only, and only on a
  pinned rasterizer.

## Scale

- **Routine task:** the loop above — the default for fixes and bounded feature
  increments within ratified product scope.
- **Standing workflow smoke:** one scripted end-to-end designer journey on the
  canonical fixture, along the library → schematic → PCB core path with save
  and reopen, run in an isolated envelope at the owner-set cadence. A smoke
  failure spawns a defect record that, as a break of previously demonstrated
  behavior, outranks feature grants on the affected surface. The smoke
  verifies the journey, never pixels, and never grows beyond its one journey
  without a numbered decision.
- **Milestone:** selector-governed. The `feature_delivery` contract fields are
  frozen at milestone selection, before milestone execution starts.
  `development_ready` requires repository-local ordinary-application evidence:
  resolvable source commit, pinned launch command, and the contract's declared
  workflow/safety results passing. Exhaustive and statistical qualification
  runs once, consolidated, at an explicitly designated candidate. Changed
  source invalidates only affected claims; recapture waits for the designated
  candidate. Missing platform, visual, accessibility or endurance matrices
  block their associated acceptance claims, not an unrelated authorized slice,
  unless a concrete safety/correctness dependency is demonstrated.

## Authority

- The owner appoints the standing project manager; the current appointment and
  its succession history live in the **appointment registry** inside
  `docs/decisions/PRODUCT_MECHANICS_059_RETAINED_RECEIPTS.md`, witnessed by
  path+marker from the Frontier. One standing manager at a time;
  no self-appointment; a bounded sub-project appointment names exact issue_ids
  and carries only the four routine decision kinds. Unsupported, revoked,
  missing or mismatched authority stays with the owner; no agent fabricates
  provenance or silently repairs an invalid grant.
- Under a verified standing appointment the manager finally decides covered
  product choices, visual assessment, implementation authorization, phase
  acceptance and successor selection, recording each decision in the existing
  task record. A satisfied gate is not reopened; granted authority is not
  re-requested. An **unclassified decision** stops its own execution until the
  manager, holding the declared `decision_classification` capability, reads
  the governing contract and records a classification; classification is not
  automatic approval, and an explicitly classified `owner_only` decision never
  routes to a manager.
- **Owner-retained:** force-push, history rewriting and destructive Git
  operations; PM029 third-party/license adoption; purchases; explicitly
  classified `owner_only` decisions; and literal human observations, which no
  permission can fabricate. A covered visual or demonstration assessment
  performed by an agent is identified honestly as agent-performed, never
  reported as a human test; requirements literally needing a person's physical
  action block their associated claims, not unrelated authorized development.
- **The manager keeps authorized product work moving while the owner is
  absent.** An explicit hold, revocation or conflicting ownership stops
  exactly its scope; a pending final acceptance, missing display or denied
  enactment stops its specific claim, not another recorded grant. Unavailable
  transport does not revoke a valid grant: record the failed communication and
  the genuinely missing decision in the task, naming the requested disposition
  and blocked action, export it, and continue separately authorized work; do
  not ask the owner to relay messages. Unavailable required review still
  blocks delivery.
- Escalation format: first consult existing research, historical behavior and
  owning specifications — if they settle the question, implement it;
  engineering judgment alone is not an escalation reason. Otherwise send one
  consolidated decision packet with recommendation, evidence, consequences and
  the exact authority requested.
- Owner use of development builds is voluntary product feedback, never a
  required manual test script. Reproduce an owner-reported defect on the
  ordinary path, repair it under this loop, and retain a focused regression.

## Records

One maintained task record per task holds the grant, done statement,
demonstration attempts, reviewer receipt and disposition, with raw evidence
linked once. Artificial fixtures remain justified for isolated
boundary/negative cases, never expanded into a campaign without naming the
delivery decision they enable. Appointment witnesses, the retained numbered
decision receipts and the preserved historical sections live in
`docs/decisions/PRODUCT_MECHANICS_059_RETAINED_RECEIPTS.md`, resolved by
path+marker from the structured Frontier; relocation changes no original
decision, actor or effect. The complete task chronology remains in
`docs/reviews/specification-history/feature-delivery-records.md`.
