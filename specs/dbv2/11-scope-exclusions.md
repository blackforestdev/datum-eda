# DBV2 — What this specification does not cover

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The outer boundary of DBV2 — what this specification does not cover.
>
> **This document GOVERNS.** The scope boundary. An absence recorded here is a DECISION, not an omission to be filled by inference.
>
> **This document MERELY CITES.** Nothing.
>
> **Upstream.** The index.
> **Downstream.** Every child: work outside this boundary needs its own authority.
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §10 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 4564–4614 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

---

## 10. What this specification does not cover

- **Import.** No converter change is authorized or specified here. The eight refusal
  families and the +1,292 projection belong to the import unit, which follows this
  spec per §1.2. The 14,950 / 97.0% figure is a **projection**: the census records
  only the first error per file, so a file credited to one fix may refuse again on
  another. **DBV2-R28** — the rendering-study refinement guides — is a ratified
  **sequencing dependency on that unit**, not on this schema.
- **Publication of the pinned corpus.** The set is **enumerated, not subtracted**:
  corpus 15,416; accepted by the current converter 13,658; installed 3,144; installed
  **and** accepted 3,143; installed **not** accepted 1; **accepted not installed =
  10,515.** The deliverable target is **10,514**, one fewer, because one listed path is
  already installed from a scratch workspace with identical source bytes and the same
  native UUID. Both numbers are correct for what they count, and no installed head came
  from a converter vintage today's code rejects.

  Its done statement needs the minimum yield fixed in §9.1 — *"present or carries a
  recorded refusal"* can be satisfied at zero imports.

  **One claim this specification previously made is WITHDRAWN:** that the publication
  route *"cannot run as written"* because it hands a migrated SQLite store to an exporter
  expecting a project directory. Measured against the live catalog, the corrected route
  **has already run** — `workspace_transactions` holds an `import` transaction taking
  generation 2→3 whose request names a `.sqlite` candidate with a selection. The
  directory-expecting exporter is real but is **not on that route**. The defective step
  belonged to one *proposed* plan and is unnecessary.

  **The route's mechanics, host configuration and remaining work are NOT specified
  here** — they are the publication unit's, and an earlier revision carried 63 lines of
  CLI invocations, `file:line` call paths, an environment-variable prescription and a
  named one-line code change inside this very section, which opens *"no converter change
  is authorized or specified here."* A scope exclusion that contains an implementation
  plan is not an exclusion. Those findings are verified and retained **in the design
  record and tracker row `dat-layer-identity-remap-qha1`'s sibling publication rows**,
  where they are actionable.

  **What bears on DBV2 and stays:** the corrected route reads a staged store **as a
  SQLite store** under schema 2, which DBV2 must therefore keep satisfiable (§7.2's
  `store_metadata` assessment); the **full-scale outcome is UNMEASURED** — no store
  holding the full 13,658 has ever been staged, the largest found on disk holds 9,108;
  and the route adds **footprints only**, so symbol publication is a separate question
  this specification does not answer.
- **The rework campaign.** Its specification and operating procedure are separate
  artifacts, fixed outside the campaign and frozen before it starts. **DBV2-R27** —
  one agent, serial — belongs there; it returns the moment anything parallel is
  proposed, and it still cannot be a textual merge of geometry. §8 H-4 blocks that
  specification, not this one.
- **Stage three's unassessed half.** §7.2 names it rather than leaving it implicit.

---

