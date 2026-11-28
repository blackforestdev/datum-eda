# DBV2 — Measured basis for the shape

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The measured problem, query cost decomposed, and each size reduction with its measured basis.
>
> **This document GOVERNS.** NOTHING NEW. This child is the MEASUREMENT RECORD for a shape governed in children 04 and 05. A figure here is evidence, never a mechanism.
>
> **This document MERELY CITES.** `SHARED_LIBRARY_ASSET_SPEC.md` §9.C C6 and C8. READ THE WARNING BELOW BEFORE RELYING ON §5.3.
>
> **Upstream.** Children 04, 05 (the shape being measured).
> **Downstream.** Child 09 (the size and performance conditions).
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §5 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 2593–2741 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

> ---
>
> **§5.3 IS THE SITE OF THE DEFECT THAT CAUSED THE DBV2 SALVAGE.** Its padstack row attributes padstack reuse to governed §9.C **C6**, which is a payload-composition contract carrying **no reuse rule**; the sharing architecture is **C7**, and is never cited for it anywhere in the pre-split specification. §5.3 also states no expected saving for that row and defines **no acceptance condition**, so no build could fail for ignoring it. The mechanism was never implemented and the library shipped at 3.8 GB against a 700 MB design goal. **This split transfers §5.3 BYTE-FAITHFULLY and corrects nothing** — the correction is a numbered decision, not a move. See child 12 for the withdrawn-measurement rule that governs how it gets fixed.

---

## 5. Measured basis for the shape

### 5.1 The measured problem

Read-only, `library.sqlite`, generation 4, `PRAGMA query_only`.

| | |
|---|---:|
| file | 1.552 GB |
| asset records | 97,567 |
| footprints installed | 3,144 of 15,416 source (20.4%) |
| **actual asset data** | **189 MB — 12%** |
| search / lookup projection | 446 MB — 29% |
| retained KiCad source (15,416 s-expression payloads) | 153,331,112 B = **146.2 MiB = 153.3 MB** |
| fingerprint / manifest records | 31 MB |
| duplicate symbol wrapper records | 145 MB |
| migration scaffolding | 109 MB |
| revision history (the journal) | 60 MB — 3.9% |
| bookkeeping per record | ~6.9 kB |
| padstack assets / padstack revisions | **56,225 / 56,227**, holding 20.1 MB |
| distinct padstacks ignoring IDs | 771 — sharing **candidates**, not confirmed |
| records edited since import | **3** |
| distinct property keys across 576,473 rows | 13, none parametric |

**88% of the file is **overhead**, which is not the same as garbage** — a distinction
the design record had to make twice. **The reclaimable share is UNKNOWN.** 446 MB of
the overhead is a *functional* search index that DBV2 must **replace at some cost**
(DBV2-R5/R6), not delete, so **no net saving can be stated until a replacement index
is sized.** The journal is not the cause — at 3.9% it is nearly free. The projection
is.

**And the asset data itself is correctly sized.** A real 2-pad footprint record is
**2.6 kB, 47% of which is drawing geometry.** DBV2-R3 is not a fight against asset
payloads; it is a fight against the 1.363 GB around them.

**Unit convention, because two figures in the design record read as a conflict and
are not one:** retained source is **153,331,112 bytes**, which is 146.2 MiB and
153.3 MB. The "146 MB" and "153 MB" figures are the same measurement in different
units. Likewise **56,225 padstack assets carry 56,227 padstack revisions** — two
different counts of two different things, not a discrepancy. This specification
states bytes where the unit could be ambiguous.

### 5.2 Query cost — decomposed

**Revision 0 attributed a 228× improvement to the table split and stated the
prototype stores were gone. Both claims were wrong.** The stores are on disk at
`/tmp/claude-1000/-home-bfadmin-Documents-datum-eda/e0ca6b77-81fd-4a80-a900-43de4855dc6c/scratchpad/v2_dedup.sqlite`
and `…/v2_split.sqlite`, dated 2026-11-22. Re-measured 2026-11-25 on read-only
copies, 13,658 footprints, query `mounting='smd' AND pad_count=2`, 1,099 rows, 20
warm iterations, median reported:

| configuration | median | query plan |
|---|---:|---|
| one table, geometry blob present, single-column index | **96.53 ms** | `SEARCH fp USING INDEX fp_mount (mounting=?)` |
| one table, geometry blob present, **composite** index | **0.437 ms** | `SEARCH fp USING COVERING INDEX m_mount2` |
| split metadata table, composite index | **0.455 ms** | `SEARCH fp_meta USING COVERING INDEX m_mount` |

**The 228× is the composite covering index, not the table split.** Row one
reproduces design record §3I's 95.59 ms and row three reproduces its 0.42 ms, but row two — the
same single table with the blob still in it — is as fast as the split. A covering
index never reads table pages, so the blob in the row is never touched. design record §3I's causal
story (*"a geometry blob in the same row drags geometry pages through memory on
every metadata scan"*) does not hold for that measurement.

**What the split is actually worth,** same stores, same method:

| query | one table | split | ratio |
|---|---:|---:|---:|
| covering filter | 0.437 ms | 0.455 ms | **1.0× — none** |
| non-covering filter (must fetch the row) | 18.09 ms | 1.08 ms | **16.7×** |
| full metadata enumerate | 16.07 ms | 13.78 ms | **1.17×** |

**DBV2-R15 therefore stands at 16.7×, confined to queries that fetch rows rather
than being answered from a covering index.** The bounded 1.17× on a full scan is
explained by large blobs living on overflow pages, which SQLite does not read for
columns a query does not select.

**Two consequences for this specification:** index shape is part of the schema
(§4.4), and DBV2-R15 is **narrowed, not withdrawn**.

**ONE disposition for R15, stated here and nowhere else — §7.1 defers to this
paragraph.** The metadata/geometry split is **ADOPTED**, on the measured 16.7× for
row-fetching queries, and it is **not** adopted on the 228×, which was the index.
Its qualification is part of the requirement: the benefit applies to queries that
**fetch rows**, is ~1.17× on a full metadata scan, and is **nil** for a query a
covering index can answer. A workload served entirely by covering indexes gains
nothing from the split and still pays its join.

**Evidence status, per clause:** the 16.7× / 1.17× / 1.0× figures are **measured**
(Python harness, prototype stores, warm, §11); the adoption is a **spec-author
decision** on that measurement; DBV2-R15's original 228× justification is
**withdrawn** (§12.1).

**v1 comparators, 3,144 footprints, key-value `properties` path:** smd + 2 pads
70.50 ms; 3-field filter 80.86 ms; full enumerate 139.01 ms. These are a 4.3×
**smaller** corpus than the prototype figures, so the two sets are not equal-size
comparisons. Where the design record states ratios it states them **per query, with
both corpus sizes named** — 168×, 65× and 12× for the three rows that have a
comparator at all — and the earlier blended *"50× to 170×"* was withdrawn because
four of its seven rows had no v1 comparator. This specification treats even the
per-query ratios as **unequal-corpus comparisons**, not speedups, and §9.3 condition
8 measures the real figures on the candidate at one scale.

**ALL figures in this subsection are a PYTHON harness against SQLite. The Rust-path
cost is UNMEASURED and no bound is claimed in either direction.** The engine adds
layers, typed deserialization and possibly IPC that the harness never exercised.
Both *"these carry to Rust unchanged"* and *"Rust will beat it, so this is a
pessimistic bound"* were struck as inference during the design work, and this
specification does not restate either.

**One further figure that must not be read as a sharing rate:** the `v2_dedup`
prototype holds 327,508 `fp_pad` rows against 3,665 stored `pad` rows. That is the
**prototype's stored count after byte-level dedup of the serialised padstack**, not a
production sharing rate. Production sharing stays contingent on geometry, process
fields and reference behaviour agreeing — the same contingent status as §5.3's 771
candidates.

### 5.3 Size — each reduction with its measured basis

DBV2-R3 is "the smallest stored footprint that preserves full fidelity." Each item
is a measured quantity, not a target. **No aggregate size target is stated** (PM051).

- **Padstack dedup** — 56,225 rows, **771 distinct ignoring IDs**. Specified as
  identity-preserving reuse of one padstack revision across footprints per governed
  §9.C C6. The 20.1 MB they hold is small; the larger figure is `owned_features` /
  `owned_feature_identity` at 138 MB including indexes. **Expected saving is not
  stated** — a reduction carries a measured figure or none.
- **Duplicate symbol wrappers — 145 MB.** 17,527 symbols and 17,527 units, 1:1. A
  unit with exactly one symbol stores one record, not two, under governed §9.C C8
  (Unit owns pin identity, Symbol owns graphics). **OPEN**, §8 H-2.
- **Migration scaffolding — 109 MB.** `migration_payloads` 35 MB,
  `migration_inventory` 22 MB, `migration_members` 11 MB, `migration_edges` 6 MB and
  siblings. Staging state for a completed migration; **droppable after cutover**,
  retaining only the provenance §6 requires.
- **Retained KiCad source — 146 MB.** Retained through development, dropped at ship
  (§6).
- **Compression is per-asset-kind optional, never global.** Measured counter-cost:
  decompression sits on the single-asset open path, the path a human notices most
  (0.091 ms measured with decompression). DBV2-R2 takes precedence over R3.

**Prototype file sizes, for the record and against misreading:** `v2_dedup.sqlite`
104,235,008 B; `v2_split.sqlite` 80,252,928 B. **97.68% of that 23,982,080 B
difference is objects the split store simply does not have** — `fp_pad` 14,213,120,
its `fpp` index 8,212,480, `pad` 860,160 and `pad_shape` 139,264 = 23,425,024 B. The
split prototype omits the padstack and footprint-to-pad link tables entirely, so it
establishes **nothing** about how much space an equivalent library would save.

---

