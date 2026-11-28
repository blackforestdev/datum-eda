# DBV2 — Retention, provenance, and stage three — storage mechanisms

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** Retention and provenance across shipment in three decided lanes, the requirement that the shipped inventory carry superseded source keys, and the stage-three verdict on which existing storage mechanisms to retain, change or replace.
>
> **This document GOVERNS.** The three retention lanes, the shipped-inventory requirement, and the recorded retain/change/replace verdicts with their ground.
>
> **This document MERELY CITES.** §7.2 names mechanisms NOT YET ASSESSED and carries them forward as stage-three work — an unassessed mechanism is not an approved one.
>
> **Upstream.** Child 04 (revision and provenance shape).
> **Downstream.** Child 10 (re-import); child 09 (integrity conditions).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §6–§7 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 2742–2880 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

---

## 6. Retention and provenance across shipment

### 6.1 Retention — three lanes, all decided

| what | policy | source |
|---|---|---|
| KiCad source artifacts | retained through development, **dropped before ship** | owner 2026-11-22; DBV2-R25 |
| Datum's own intermediate rework copies | **retained** | owner 2026-11-24 |
| import tooling | not shipped | owner 2026-11-22 |

**A consequence of lane (c) that governs this whole document: a permanent artifact
cannot cite a transient one as its route.** The import tooling is scheduled for
deletion, so any clause in this specification whose meaning depends on that tooling's
CLI verbs, call paths, configuration files or field values **stops being evaluable the
moment the lane is executed.** That is a durability defect, not merely a misplaced
detail, and it is why §10's publication bullet was compressed to the facts that survive
the tooling's removal (§12.16) and why §9.1 condition 2's bar is stated so it can be
evaluated from the store alone. **An acceptance bar that cannot be evaluated once the
tooling is gone is not a bar on the database.**

Owner, 2026-11-22: *"why is the kicad anything being stored? once the database is
created we have no need for the tooling use to import the data or the source
artifacts."* And on ship: *"before it goes live all kicad work will be gone."* The
source is a **build-time input**, not stored data.

**DBV2-R24 — Datum ships this library**, and no asset reaches a user in its imported
form. Owner's controlling sequence: *"importation of the assets and recodeing to the
database is just the begnining not the end."* Import, then rework, then ship.

**DBV2-R25 — origin status is a per-asset pass/fail criterion** with a recorded
basis, graded by the rework campaign. It is `origin_status` + `origin_basis` in
§4.3, typed, not free text, and it must not become a third empty column beside
`standards_basis` and `style_profile_assertions` (both measured empty across all
97,567 assets).

The predicate is mechanically checkable **while source is retained**: every migrated
revision's provenance carries `sources[].retained_blob` and the raw bytes are in
`content` (measured: 15,416 s-expression payloads, 146 MB). The check asks *"does any
inherited expression survive?"* — no coordinate, curve or arc parameter inherited
from source; courtyard, silk and mask derived by Datum's rules; text placement from
Datum's layout rules; naming by Datum's convention; symbols drawn to the ratified
style profile. **Strictly-parametric footprints pass by construction** — nothing was
inherited, because the land pattern is computed from a package code and a published
dimensional standard.

**Measured size of that lever, and it is smaller than the roadmap assumed.** Of
15,416 footprint names, **3,492 (22.65%)** match a strict parametric family where a
published package code plus size, pitch and pin count determines the land pattern;
**11,924 (77.35%)** do not.

| family | count |
|---|---:|
| pin header / socket array (`PinHeader_NxM`, `PinSocket_NxM`) | 2,070 |
| QFN / DFN / SON / LGA | 525 |
| SOIC / SOP / SSOP / TSSOP / MSOP | 267 |
| DIP / SDIP / PDIP | 183 |
| BGA / CSP | 115 |
| chip 2-terminal metric (`R_0402_1005Metric` form) | 102 |
| screw terminal array | 91 |
| QFP | 83 |
| SOT | 56 |

The unmatched remainder is dominated by vendor-specific geometry no package code
determines: Connector_Molex 812, Inductor_SMD 668, Connector_JST 558,
Capacitor_THT 384, Connector_FFC-FPC 372.

Three consequences for this specification:
- **The generate-rather-than-store lever is capped at roughly one fifth of the
  corpus.** Real, but not the dominant term in DBV2 sizing, and DBV2-R1 must not be
  set on an assumption that most of the corpus is generatable.
- **The largest generatable block is connectors-on-a-grid (2,070), not IC packages
  (1,229 across all six IC families).** A generator built IC-first would address the
  smaller half — the opposite of the intuition the roadmap has carried.
- 102 chip 2-terminal metric entries is small for the most mechanically regular
  family in electronics, which suggests the passive libraries are already
  near-minimal and the bulk is genuinely irregular.

**The predicate above is a STEWARD PROPOSAL, not an owner-ratified bar** (§8 H-10).
The owner ratified that origin status *is* a per-asset pass/fail criterion; he did
not ratify *"no inherited coordinate from `retained_blob`"* as the test. Freezing an
acceptance bar graded by the process that executes it is exactly what CLAUDE.md
forbids, so this predicate needs ratification before the rework campaign grades a
single asset against it.

### 6.2 The shipped inventory must carry superseded source keys

The picker suppresses a stale refusal after a repair by walking active revision
history keyed on **source locator and source-file fingerprint**
(`library_store/v2/search.rs:49`, the single reader of per-record revision history).
The §4.7 revision record lists the **native content hash**, which identifies
different bytes.

**Removing the source payload at ship therefore breaks refusal suppression unless
DBV2 carries a durable superseded-source key.** DBV2 specifies that the development
inventory and the shipped inventory are declared **separately**, and that the shipped
inventory retains, per asset, the superseded source keys needed to answer *"which
source keys have been superseded"* without a `revision_parents` parent walk.

---

## 7. Stage three — storage mechanisms: retain, change, replace

**This stage is not complete and this specification does not pretend it is.** §7.1
records what is assessed. §7.2 records what is not. A structure absent from both
lists has not been considered, and **silence here is not retention** — that was
revision 0's error (§12.3).

### 7.1 Assessed, with a verdict and its ground

| mechanism | verdict | ground |
|---|---|---|
| key-value `properties` for queryable fields | **REPLACE** with §4.3 typed tables | 576,473 rows, 13 keys, N self-joins for N fields; measured 70.50 ms |
| key-value `properties` for parametric values | **RETAIN** in the interim | §4.5 — no parametric population exists to lay out |
| `search_documents` | **RETAIN**, already governed as rebuildable | §9.B states it; §4.9 extends the rule |
| single-table metadata + geometry | **CHANGE** to split — disposition owned by §5.2, qualified to row-fetching queries; not re-decided here | §5.2 |
| single-column indexes on filter fields | **REPLACE** with composite covering | §5.2, this is where the 228× actually was |
| `migration_*` staging relations | **DROP** after cutover | §5.3, 109 MB of completed-migration state |
| retained source blobs in `content` | **DROP** at ship, retain in development | §6.1 |
| `deny_unknown_fields` on payload types | **CHANGE** — relax on payloads, retain on wire types | §4.9, 17 measured occurrences conflict with R14 |
| `migration::begin` generation-0 precondition | **CHANGE** | §4.8 — it is what makes re-import impossible |

### 7.2 NOT yet assessed — carried forward as stage-three work

The following governed §9.B relations are **not** assessed by this document. Revision
0 listed them as "UNCHANGED", which asserted a verdict this specification had not
earned:

`store_metadata`, `content`, `records`, `assets`, `revisions`, `revision_parents`,
`dependencies`, `collection_members`, `workspace_heads`, `library_transactions`,
`local_ids`, `resolved_snapshots`, `adoption_receipts`.

Each needs the same treatment as a §7.1 row: a verdict with a ground. Until then
they continue to govern under `SHARED_LIBRARY_ASSET_SPEC.md` §9.B **by default, not
by decision.** Two carry a known question already: `content` as the single blob home
interacts with §5.3's compression decision, and `collection_members` /
`dependencies` are part of the 446 MB projection measured in §5.1.

---

