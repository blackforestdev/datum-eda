# DBV2 — Acceptance — conditions on the reshaped import

> **Child document of [Library Database DBV2 — specification](../LIBRARY_DATABASE_DBV2_SPEC.md)**, which is the
> canonical entry point and the reader's map. **Read the index's standing rules first.**
>
> **Normative scope.** The conditions on the reshaped import.
>
> **This document GOVERNS.** The import-lane acceptance conditions. The native/import boundary is drawn THROUGH the conditions themselves (Revision 29), so an import condition never satisfies a native one.
>
> **This document MERELY CITES.** Import-tooling contamination was REMOVED from the acceptance bar by Revision 13 — do not reintroduce a condition that grades the importer instead of the library.
>
> **Upstream.** Child 09 (the native lane that precedes it); child 03 (field retention).
> **Downstream.** `crates/engine/src/import/kicad_footprint_library/**` — frozen under PM011 unless explicitly authorized.
>
> **Classification:** `pending`, inherited from the parent specification — DRAFT,
> unratified, **authorizing no implementation.** A split cannot change a classification.
> **Roadmap placement:** NONE YET. An evidence-traceability route with roadmap placement
> is an open requirement for promotion to `governed`; it is not satisfied by this split.
>
> **Provenance.** §9.5 of the pre-split `LIBRARY_DATABASE_DBV2_SPEC.md`, lines
> 4023–4563 at commit `81a9afaf`, transferred **BYTE-FAITHFULLY. No normative
> rewording was performed in the split.** Section numbers below are the ORIGINAL numbers
> and are deliberately unrenumbered so every existing citation still resolves.
>
> **A CROSS-REFERENCE NEVER CARRIES NORMATIVITY.** Every mechanism has exactly one
> normative home. A citation into another document — including the §9.C citations in this
> file — binds nothing here.

---

### 9.5 Conditions on the reshaped import

These grade the import unit against this specification. They are here because a
shape requirement with no acceptance condition is prose.

> **NATIVE ACCEPTANCE AND IMPORT ACCEPTANCE ARE SEPARATE, AND CONDITIONS 36–38 CONFLATED
> THEM.** Owner-directed. Those three graded storage, search, editing and pin rendering —
> all **native database** capabilities — against **KiCad import results**, which makes
> DBV2 acceptance depend on a corpus conversion. That is the V1 failure mode at the
> acceptance layer in its last remaining form.
>
> **It also produced a direct counting conflict**, measured 2026-11-25:
>
> | condition | what it requires |
> |---|---|
> | **35** | all **31** `Panelization.pretty` sources are **refused** (R33) |
> | **36** | `description` and `tags` are populated across the corpus — and **all 31 of those panelization sources declare both fields** |
>
> **The 31 cannot simultaneously be refused and contribute to a field-coverage count.**
> Worse, **two of them are already in the 3,144-footprint baseline** —
> `MouseBite-Slot-Jumper_01005` and `MouseBite-Slot-Jumper_0201`, verified installed in
> the live store — so R33 does not merely refuse future imports of that class, it requires
> **removing two installed assets**, and §9.3 condition 16's baseline-survival reporting
> must name that disposition explicitly rather than record them as unexplained losses.
>
> **THEREFORE, in two stages and in this order:**
>
> **Stage one — NATIVE, on authored fixtures, no import involved.** Storage, editing,
> search (condition 36's named must-appear and must-exclude results, authored directly),
> pin rendering and decoration, the triage record, the basis invariants, and every §4.3
> column round-tripping. **A DBV2 candidate must pass stage one with zero imported
> assets.** If a capability cannot be demonstrated on an authored fixture it is not a
> database capability.
>
> **Stage two — IMPORT, graded separately and after.** Every source accounted for as
> admitted or refused-with-cause. **Field fidelity is graded over the intersection of
> three sets: assets that were ADMITTED, of the KIND the field belongs to, and whose
> SOURCE DECLARES that field.** A refused panelization source is not a missing
> `description`; a graphic asset is not a footprint (§9.1 condition 2); and a source that
> never declared `ki_fp_filters` is not a fidelity failure. The denominator is stated with
> every fidelity figure. And the disposition of the two baseline jumpers is named
> (§9.1).
>
> Conditions 36, 37 and 38 below are **stage-one conditions on authored fixtures**; their
> corpus figures are *sufficiency evidence that the field is worth having*, never the
> test's input.

26. **[DOWNSTREAM]** **Field fidelity on ADMITTED assets, not only on the yield** (§3.9) — **a
    CATALOG-ONBOARDING condition, not a DBV2 one.** Body dimensions, body height,
    IPC/standards/process basis, `models_3d` and the full `attr` token set are populated
    wherever the **admitted source of the relevant kind declares them**, or carry an
    explicit recorded finding, with the denominator stated per figure (§9.5 stage two).

    > **An earlier version said a catalog meeting the count with these fields empty
    > *"fails this specification."* WITHDRAWN** — that made a DBV2 acceptance decision
    > contingent on a corpus-conversion result, which is the dependency §9.5's two stages
    > exist to break. Empty fields fail the **catalog's own** Phase A field-fidelity
    > acceptance; **DBV2's verdict does not move.** DBV2 is accepted on whether the fields
    > exist, are typed, round-trip and are queryable (condition 11).
27. **Refusal granularity** (§4.11) — **two identifiers.**

    **27N — [NATIVE].** DBV2 must be able to express *"admitted, with a named primitive
    dropped"*: author an asset, record a per-primitive `asset_triage` finding against it,
    and both the asset and the finding survive a reopen and a projection rebuild. DBV2
    states that an asset is refused only when **unrepresentable as a whole.**

    > **27D — [DOWNSTREAM]. Which primitives a converter drops, and the instruction to
    > drop rather than refuse, are catalog-onboarding decisions** — the 51 files carrying 96 zero-length `fp_line`
    > nodes and the 3 with degenerate arcs are that unit's negative control, not DBV2's
    > (§12.32). This specification does not instruct an importer on which primitives
    > qualify.
28. **A net tie's declared pad group is CARRIED, not just noted** (§4.11, §4.12).
    Recording a finding while dropping the tie group loses the one piece of data that
    makes the asset electrically correct, so this condition has two levels and they are
    reported separately.

    **Specimen, and it is required:**
    `/usr/share/kicad/footprints/NetTie.pretty/NetTie-3_SMD_Pad2.0mm.kicad_mod`, which
    declares at line 59 `(net_tie_pad_groups "1, 2, 3")` and at line 58
    `(attr exclude_from_pos_files exclude_from_bom allow_missing_courtyard)` — so the
    same three-pad specimen exercises the tie group, the three-token `attr` loss of
    §3.9, and the courtyard waiver of condition 31 at once. Measured: **39 corpus files
    declare `net_tie_pad_groups`.**

    **28N — [NATIVE], and it is two levels.**

    **(a) Stored** — **author** a footprint declaring pads 1, 2 and 3 as an intentionally
    connected group. The group is **typed data** on the footprint, not three unrelated
    pads plus a comment, and it survives reopen and rebuild.

    **(b) Engineering-supported** — **DRC distinguishes the declared intentional
    connection from an accidental short**: a short across pads 1–3 raises no violation,
    while an otherwise identical short across two pads *not* in a declared group still
    does. Negative control required; a DRC that suppresses shorts inside any footprint
    passes (a) and fails (b).

    **28D — [DOWNSTREAM].** That the **39** corpus files declaring `net_tie_pad_groups`
    import with their groups preserved — and that an `unsupported_source_feature` finding
    alone **fails capture** — is catalog-onboarding conversion (§9.4A).

    Features Datum genuinely cannot model import with an `unsupported_source_feature`
    finding naming the feature, which is level (a) only. **The group-bearing population is
    accounted for by condition 27D — all 44 group-bearing sources, with the 10
    panelization files reported separately as R33 refusals — not by the census's 12 first
    refusals.** The loss is then visible and re-importable rather than silent.
29. **[NATIVE]** **Padstack shape** (§4.12). A pad with an authored clearance round-trips and is
    distinguishable from an inherited one; an oval bore and an offset bore round-trip;
    a polygon land with a rect anchor, an authored stroke width and a through bore
    round-trips; and an **authored** unnamed copper land — created in Datum, not
    imported — **survives a reopen of the footprint with its copper intact and creates no
    `PackageTerminal`.** *That an unnamed land arrives from a KiCad `custom` pad is
    conversion and is downstream (§9.4A).*

    **Pad corner chamfer — two specimens, because ratio and corner are independent
    (§4.12e):**
    - a **ratio-only** pad — `chamfer_ratio` stores and round-trips with an **empty corner
      set**, and no corner is chamfered;
    - a **rotated** pad with an explicit corner selection — the chamfer appears on the
      selected corner **in the pad's own frame**, verified **on its physical layer** after
      placement. **Negative control:** a resolver applying the corner in board space
      chamfers the wrong corner on a rotated pad, which is geometrically valid, visually
      plausible, and wrong.
30. **[NATIVE]** **The DRC sequence is observable, and the outline is never touched** (§3.11, §4.13).
    **REPLACES an earlier condition that required a footprint's cut-out to appear in the
    resolved board outline and fabrication output** — which an implementer following it
    would have had to satisfy by violating the owner's design rule, and which contradicted
    condition 39 in committed text (§12.31).

    What is graded instead is the **warning lifecycle**, in three steps on one board:

    | step | expected |
    |---|---|
    | place the edge connector **across** the board edge | a DRC warning is **raised and visible** |
    | **move it clear** of the edge | the **same warning clears** |
    | **remove it** | the outline **and** the fabrication profile **still match the starting board**, byte for byte |

    - **The warning must clear on its own**, not on a rebuild or a reopen: a violation
      that persists after the cause is removed is as wrong as one that never appears.
    - **A warning is not an error.** Owner-directed: *"sometimes designs require that
      compoents footprint must violate the edge DRC"*, so the design remains valid and
      the board remains fabricable with the violation outstanding and knowingly accepted.
    - **The starting board is the reference for step three**, so this condition also
      detects a merge that is applied and then imperfectly reverted — which a
      place-then-inspect test would pass.
31. **Courtyard state is correct per asset — four states, and a waiver is not a
    defect** (§3.4, H-12). Every imported footprint carries one of `waived`,
    `inherited`, `derived_verified` or `unresolved`, and the grading is per state, not
    a single count:

    **31N — [NATIVE].** **Author one asset in each of the four states** and confirm each
    is stored, queryable and distinguishable at every surface — in particular that
    `waived` and `unresolved` do **not** render or report identically, and that an
    authored `waived` asset **never acquires a fabricated courtyard**.

    **31D — [DOWNSTREAM].** That the **205** measured source files declaring
    `allow_missing_courtyard` import as **`waived`** with **zero** of them carrying a
    fabricated courtyard is catalog-onboarding conversion (§9.4A).

    The remaining per-state requirements apply to both identifiers:
    - A footprint with source courtyard artwork and no verified body dimension imports
      as **`inherited`**, with the contour preserved — including the measured arc
      shapes (218 files carry a courtyard-layer arc; the dominant unsupported form is
      one arc plus three straight edges, 80 files).
    - **`derived_verified` requires both inputs verified.** An inferred body dimension
      with an unverified density class yields `unresolved`, never
      `derived_verified` — two unverified inputs do not make a verified clearance.
    - **`unresolved` is reported to the designer and to DRC as unknown**, and is
      distinguishable from `waived` at every surface. Negative control: a `waived` and
      an `unresolved` asset must not render or report identically.

    **What the earlier wording got wrong, kept here so it does not return:** *"every
    imported footprint has a courtyard"* would have forced a fabricated clearance onto
    205 assets whose authors explicitly declared none applies.

32. **Shared drawing preserves electrical identity (R11, §3.2) — two identifiers.**

    **32N — [NATIVE].** Required case: two
    Parts bound to **one shared symbol drawing** whose pin numbering differs — the
    verified pair is **2N7000** (pin 1 = S, pin 3 = D) and **BS107** (pin 1 = D,
    pin 3 = S) from `Transistor_FET.kicad_sym`. Place both from the schematic and carry
    both to a board. **Each Part's pin numbering, pin electrical roles and pin→pad map
    arrive unchanged**, so the net attached to the source of one is attached to the
    source of the other — not to its drain.

    **Negative control, and it is the point of the case:** an implementation that
    collapses a signature group to one asset and shares the pin mapping with the drawing
    passes every geometric check and **fails this condition.** **Two authored Parts on one
    authored drawing are sufficient** — no corpus is required to demonstrate that a shared
    drawing must not carry numbering.

    **32D — [DOWNSTREAM].** The standing regression over the measured **434 signature
    groups / 4,260 symbols** differing in pin assignment or anchor tuple — *no group
    collapsed without a per-member electrical comparison* — is a **catalog-onboarding**
    obligation (§9.4A), since it grades a corpus-wide decision rather than a native
    capability.

33. **[NATIVE]** **An incomplete mechanical export FAILS rather than completing** (§3.6, R29). A
    vocabulary test is not sufficient, because the **escalation** is keyed on a KiCad
    layer **name** and R29 removes those names. This condition grades **exit code and
    whether an output file is written — not whether a message exists**, because a message
    already exists unconditionally at load (§3.6).

    **Fixture:** a footprint whose **courtyard or fabrication** artwork includes an arc
    outside exact arithmetic range — the same class as the census's 102 `ArithmeticRange`
    cases, and it must carry width > 0, a non-nil uuid and non-collinear anchors or
    `range_finding()` returns `None` — placed on a board whose stackup carries that
    mechanical layer under **Datum's own layer-function name**, not `F.Fab` / `F.CrtYd`.
    Exported through **`mechanical.rs:326` via the single-layer CLI command**
    (`layer_commands.rs:73`), which passes `Some(layer)` and no preflight.

    **`layers.rs:630` must NOT be the graded path.** It passes `selected_layer = None`,
    which makes the filter unreachable, so it reports correctly under Datum-named layers
    and would read as a pass against a path that cannot exhibit the defect. It belongs in
    the controls, not the test.

    - **The export fails and writes no output file.** The arc's geometry cannot be
      represented, so the export must refuse rather than emit a gerber that silently
      lacks it. Passing requires that the escalation survive the stackup layer being
      named in Datum's vocabulary — i.e. it is keyed on **layer function**, not on
      `l.name.eq_ignore_ascii_case(finding.role)`.
    - **Observables, captured separately:** exit code, whether `out` exists afterwards,
      the written gerber's flash/aperture count, and **stdout and stderr captured apart
      from each other** — the whole finding turns on a message going to stderr while the
      command returns success, so lumping the streams measures the wrong thing.
    - **Negative control, and it is the point of the case:** run the same fixture on
      today's code. The finding is `continue`d away at `artwork.rs:26-33` because the name
      comparison fails, `:50` never bails, and **the gerber is written with a zero exit
      code while a stderr line from load reports the finding.** The defect to observe is
      the **successful completion**, not an absence of output.
    - **Status: PREDICTED from the code, NOT measured — and deliberately so.** The
      measurement is deferred rather than dropped, and the complete fixture specification
      lives in tracker row `dat-layer-identity-remap-qha1` (comment dated 2026-11-25)
      together with the sibling row `dat-layer-identity-remap-qha1.3`, so any session can
      execute it without this conversation. It needs a native project with two stackups
      differing only in one layer's name and a guarded `datum-eda` build. **Everything
      this condition asserts is enumeration, independently verified in two sessions**
      (§3.6, §12.9–§12.12); the run would confirm predicted behaviour rather than
      establish the finding. The word "predicted" is replaced only by observed stdout,
      stderr, exit code and flash count. **Status: predicted from the code, NOT yet measured** — the
      measurement needs a native project fixture and a guarded build, and is in progress
      (`qha1.3`). The word "predicted" is replaced only by an observed run.
    - **Counter-case, so the condition does not over-reach:** a **silkscreen** export
      must **not** be required to report mechanical withholding. `unassigned_mechanical`
      never holds silkscreen layers and `ArtworkRangeFinding` has no silkscreen role, so
      a report there would concern geometry irrelevant to the run. Verified caller map:
      the only `require_fabrication = false` caller is `artwork.rs:60` inside
      `silkscreen_artwork`.
    - **Second counter-case, which is also the severity control:** the `None`-selector
      preflight path (`layers.rs:630`) **must** report and bail under Datum-named layers.
      That proves the name comparison is the discriminator rather than something else,
      and it bounds the exposure — set-export flows are protected by preflight
      (`set_export.rs:15`, `manufacturing/scope.rs:51`) while the single-layer command
      (`layer_commands.rs:73`) is not.
    - **`unassigned_mechanical` is already adequately surfaced** (§3.6) and is not what
      this condition grades; the GUI notice at `native_board_graphics.rs:111` is the
      behaviour the mechanical paths already match.

34. **Adhesive data is preserved in all three classes — nothing is deleted** (§3.5,
    R30/R31/R32). The vocabulary goes; the data does not.

    **34N — [NATIVE].** **Author** an adhesive deposit as `process_definition` data —
    `{ uuid, face, center, diameter_nm }` with `diameter_nm` the **painted** extent
    (§3.5) — plus a footprint carrying a body-feature contour and a keepout with a mixed
    layer span. All three store, round-trip and are queryable, and **no adhesive layer
    appears in the native vocabulary.**

    **34D — [DOWNSTREAM].** Everything below is **conversion of the measured corpus split
    (56 / 25 / 1, zero exceptions by producer)** and belongs to catalog onboarding
    (§9.4A). Graded per class:

    - **56 filled glue dots → typed deposits, with the PHYSICAL extent verified.** Each
      imports as `{ uuid, face, center, diameter_nm }`, carried as `process_definition`
      data and **not** as a drawing layer.

      **Required specimen and value:**
      `Crystal.pretty/Crystal_SMD_5032-2Pin_5.0x3.2mm.kicad_mod` — radius 0.40 mm,
      stroke 0.10 mm, filled — must import as **`diameter_nm = 900000`**, the painted
      extent (§3.5). **Negative control: `800000` fails.** That is the value a
      twice-the-radius implementation produces, it is wrong by 11% of the deposit, and no
      geometric or schema check distinguishes it from the correct one — only this value
      does.
      Negative control 2: an implementation that **deletes** the geometry — which an
      earlier draft of this specification instructed — fails, because R32's record is then
      empty.
    - **25 unfilled outline-ring files → artwork preserved for relayering.** The contours
      survive with their stroke widths, are **absent from any adhesive/glue process
      output**, and each asset carries a `legacy_process` triage finding for rework
      (§4.11). Specimen class detail: a ring whose stroke exceeds its own radius is not a
      dispensable deposit, so admitting it as one is a failure.
    - **1 rule-area file → ALL FIVE restrictions and the layer span preserved, per
      polygon.** The sensor specimen in condition 18. Measured: each of its four zones
      carries `(keepout (tracks not_allowed) (vias not_allowed) (pads not_allowed)
      (copperpour not_allowed) (footprints not_allowed))` — **five prohibitions × four
      polygons = 20 explicit restrictions.**

      **A track-only check verifies 4 and misses 16.** Passing requires all five
      restriction kinds to survive on each of the four polygons, together with the
      `"F.Cu" "F.Adhes" "F.Paste"` span. **Silently dropping `F.Adhes` from the span
      fails, and so does importing the polygons as track-keepouts only** — which is what
      a v1-shaped `CopperPourKeepout` would produce, since it carries one restriction
      kind (§3.4).
    - **Across all 82:** zero native assets retain an adhesive *layer* in their
      vocabulary, and zero source adhesive nodes are lost without either a native
      representation or a recorded finding naming them.

35. **Panelization is outside the native asset model — two identifiers, and the native
    one is the load-bearing half** (§3.11, R33).

    **35N — [NATIVE], and the refusal keys on DECLARED INTENT rather than on geometry.**

    **The ambiguity this resolves:** a mouse-bite break tab and a legitimate hole-only
    mounting footprint can be **geometrically indistinguishable** — both are non-plated
    holes in a row — and **R26 requires the second to be accepted** (§3.3). A refusal keyed
    on hole patterns would reject lawful mounting hardware.

    **So what is refused is the DESIGNER'S EXPLICIT REQUEST for panel scope**: authoring an
    asset that **declares a panel-scoped feature kind** — a break tab, a mouse-bite, a
    v-score line — i.e. a feature whose declared purpose is **separating one board from
    another**. That declaration is what R33 places outside the library's asset model, and
    it is a **named intent the designer supplies**, not a shape the library infers.

    **Three assertions, and the second is what makes the first meaningful:**
    1. **Authoring an asset with a declared panel-scoped feature kind is REFUSED**, with a
       reason naming the absent panel scope.
    2. **An ordinary hole-only mounting footprint with a similar hole pattern is
       ACCEPTED** — R26's asset class is untouched, and an implementation that refuses it
       **fails**, having implemented a geometry filter rather than a scope boundary.
    3. **Query active library assets after the refusal: the refused asset is absent.** A
       refusal that reports an error and still stores the asset has not refused it.

    **Separately, and not as part of the refusal test:** a board **already pinned** to a
    retired panelization revision **still reopens and resolves it** (§9.3 condition 16N).
    R33 removes the class from the authoring surface, not from a design that already used
    it. *These are two different checks and must not be collapsed: the first is about what
    the library accepts, the second about what an existing design keeps.*

    **DBV2 designs no panel tooling.** It states only that a declared panel feature is not
    a library asset; where such a feature does live is a roadmap question (§3.11 item 5).

    > **Why this is required and why condition 39 does not cover it.** A library could
    > **admit** a mouse-bite panel feature as an ordinary footprint, leave the authored
    > board outline untouched, and **pass condition 39** — because 39 grades only that the
    > outline is unchanged. The asset would then exist in the native model, which is
    > exactly what R33 forbids. **Condition 39 tests the outline; 35N tests the asset
    > model.**

    **A board already pinned to a retired panelization revision still resolves it**
    (§9.3 condition 16N) — R33 removes the class from the library's authoring surface, not
    from a design that already used it.

    **35D — [DOWNSTREAM].** The **31** `Panelization.pretty` source files — 9
    `BreakLine_*`, 22 `MouseBite-*` — import as **refusals carrying a recorded reason that
    names the absent panel scope**, not as footprints and not as silent drops (§4.11), and
    the disposition of the **two installed baseline jumpers** is named (§9.1).

    - **Negative control shared by both identifiers:** an implementation that admits a
      declared panel feature as a footprint **fails** — in 35N when authored, in 35D when
      imported — because that is the modelling error R33 exists to refuse, and the corpus
      exhibits it while the corpus is not authority (§11, rule 8).

36. **A designer finds a part by what it IS, not by its filename** (§3.9, R1) — **two
    identifiers.**

    **36N — [NATIVE].** The search vocabulary is carried, not overwritten, on authored
    records.

    - **Graded on AUTHORED FIXTURES, with zero imported assets.** Author a footprint
      directly in the store with a description and a non-empty tag set; it round-trips,
      both fields are queryable, and both survive a projection rebuild (condition 15).
      *The corpus figures — `descr` on 15,415 of 15,416 and `tags` on 15,279 — are
      **sufficiency evidence that these fields are worth having**, and are graded in the
      import stage, not here.*
    - **Negative control, and it is the one that matters:** `tags` must not contain
      `source-format:kicad` as its only member. That is what `convert.rs:70` writes
      today, and because the field is **occupied** rather than empty, a check that merely
      asserts "tags are present" **passes on the defect**. The test asserts source tokens
      are present — e.g. a `PCIe` card-edge footprint carries `PCIe`.
    - **Free-text search has a NAMED result that must appear and a NAMED result that must
      be excluded.** The earlier wording — *"a search for `connector THT 2 row 2.54 pitch
      header` returns the matching footprints"* — **specified a query that returns
      nothing**, and that is measured, not suspected:

      | search surface | sources matching all seven terms |
      |---|---:|
      | name + `descr` + `tags` | **0 of 15,416** |
      | the same, **plus the library-family name** | **326** |

      The seven terms are all real corpus tokens, but no single asset carries all of them
      in its own fields: `connector` lives in the **library-family directory**
      (`Connector_IDC`, `Connector_PinHeader`, …), not in the footprint's name,
      description or tags.

      **So this condition first requires a decision DBV2 must state, and §4.3 states it:
      whether the library-family name participates in search, and how terms match.** DBV2
      specifies **yes** — `library_family` is a searchable field on `footprint_meta` — and
      **term matching is case-insensitive substring over the union of `library_family`,
      `name`, `description` and `tags`, with all terms required (AND, not OR).** Without
      the family field the measured answer to the designer's most natural query is zero
      results.

      **Must appear:** `Connector_IDC/IDC-Header_2x08-1MP_P2.54mm_Latch_Vertical` — a
      2-row 2.54 mm through-hole header, one of the 326.
      **Must be excluded:** `Connector_PinHeader_1.27mm/PinHeader_2x08_P1.27mm_Vertical` —
      same connector family, same 2 rows, same 8 positions per row, **different pitch**, so
      the `2.54` term must exclude it. A matcher that drops unmatched terms, or ORs them,
      returns this and fails.

      **Both are AUTHORED as fixtures for 36N** — two records carrying those
      `library_family`, `name`, `description` and `tags` values, written directly into an
      empty store. The corpus is where the pair was *found*; it is not where the test gets
      them.

    **36D — [DOWNSTREAM].** **Re-run the same query against the IMPORTED catalog** and
    expect the same two outcomes — `IDC-Header_2x08-1MP_P2.54mm_Latch_Vertical` present,
    `PinHeader_2x08_P1.27mm_Vertical` absent — plus the corpus-wide field coverage
    (`descr` on 15,415 of 15,416, `tags` on 15,279) over **admitted** assets whose sources
    declare the field. **36N proves the index works; 36D proves the conversion filled
    it.**

      **That gives the designer workflow, the index design and §9.3's performance test the
      same observable behavior**, which none of them had while the query returned nothing.
    - **A provenance marker belongs in provenance, not in `tags`** — a native schema rule,
      graded on an authored record: a marker written to the asset's provenance is readable
      there and **absent from `tags`**, so `tags` carries only authored vocabulary.

      *The specific `source-format:kicad` marker, and the proof that moving it out of
      `tags` loses nothing on imported assets, is **catalog-onboarding** work. A
      `source-format:kicad` fixture has no place in a test that must pass on an empty store
      with zero imports (§12.32).*
    - **`datasheet` is unwritable without a basis.** Negative control: an attempt to
      write a `datasheet` value with no `datasheet_basis` is **refused by the schema**,
      and a value whose basis is `derived` does not satisfy R17's authored-or-corroborated
      requirement (§4.6). **This grades the invariant, not where any particular value came
      from** — a sourcing rule would be import-unit work (§12.24).

37. **[NATIVE]** **A shared drawing cannot carry pin numbering** (§3.1, §3.2, R11). The required
    structural check, and it is the one an implementation built on today's types fails
    while satisfying every other condition:

    - **The pin number is a field of the Unit's `Pin`, not of `SymbolPinAnchor`.** Grep
      the native model: `Pin` carries a number and no symbol-side anchor does. Today the
      reverse is true (`pool/pin.rs:7` has none; `pool/symbol.rs:79` has it).
    - **Pin identity is not derived from the pin number.** Negative control: two Units
      that differ only in numbering produce pins whose **identities are unrelated to the
      numbers**, so a renumbering is not a new Unit. Today `pins.rs:53` interpolates the
      number into the pin UUID.
    - **Condition 32's 2N7000/BS107 pair passes through a shared drawing** — which it
      cannot if the number lives on the drawing. Conditions 32 and 37 are the same
      requirement checked from the data side and the type side; **an implementation can
      pass 32 by not sharing and still fail 37.**
    - **The RESOLVED pin-to-pad mapping is demonstrated for both Parts** (§3.1). One
      drawing, **one Unit**, two Part↔Unit bindings: 2N7000 resolves pin 1 → S and pin 3 →
      D, BS107 resolves pin 1 → D and pin 3 → S, **and both are placed and carried to a
      board where the pad each net lands on is checked.** The test reads the *resolved*
      value, not the stored one on either object — an implementation that stores correctly
      and resolves in the wrong precedence order passes an inspection and fails a board.
    - **Negative control on the precedence:** a Part with **no** binding override resolves
      to the Unit default, and a binding overriding **one** pin leaves the others at their
      defaults. A resolver treating a partial binding as a complete replacement silently
      renumbers the pins it was not told about.

38. **The symbol and unit axes carry what the source models** (§3.9) — **two
    identifiers.**

    **38N — [NATIVE].** Graded on authored fixtures, with two constants as negative
    controls:

    - **`swap_group` is not 0 on every row — proven on an EXPLICITLY AUTHORED nonzero
      group.** Author a unit with two pins in swap group **1** and one pin in group **0**;
      the stored unit reports `swap_group_count` 1, the two grouped pins report group 1,
      and the ungrouped pin reports 0. `pins.rs:81` hardcodes 0 today, so a check asserting
      the column exists passes on the defect.

      **The group is authored, never inferred.** Passing must not require deciding which
      pins are electrically interchangeable — that is a judgement the test has no basis to
      make and a library must not guess (§3.2's 2N7000/BS107 lesson). The fixture states
      the grouping; the test checks it survived.
    - **`decoration` is not `None` on every row.** Author one pin of each decoration
      Datum supports — at minimum `inverted` and `clock` — and each **renders with its
      mark**; an inverted pin without its bar reads as the opposite of the circuit.
      *Sufficiency evidence, graded in the import stage: 1,842 non-line pin graphics
      across 56 source libraries — inverted 1,194, clock 516, input_low 61, output_low 38,
      inverted_clock 28, clock_low 3, non_logic 2.*
    - **An authored alternate pin function round-trips.** Author a pin carrying one
      alternate; it stores, is queryable through `has_alternate_functions`, and survives a
      rebuild. *Import-stage grading, separately: alternates either import or refuse with a
      recorded finding naming them — **876,081 declarations across 47 of 223 source
      libraries** — and `alternates: Vec::new()` beside a populated native field with no
      finding fails.*
    - **Every electrical type Datum supports round-trips on an authored pin**, one pin per
      type. *Import-stage grading: the two unmapped source types, `unspecified` 33 and
      `free` 25 across 13 libraries, import or refuse by name.*
    - **`description`, `keywords`, `datasheet`, `footprint_filters` and
      `source_footprint_ref` are queryable on `symbol_meta`** — authored directly, each
      with a non-empty value, each reachable by search after a reopen. This grades
      **reachability**, which is the native capability.

    **38D — [DOWNSTREAM].** **Symbol and pin fidelity on ADMITTED symbols**: keywords,
    datasheet, footprint binding, swap groups, decorations and alternates are carried from
    each admitted source that declares them, with the denominator stated per field
    (non-empty on 98.5%, 98.4%, 96.6%, 95.0% and 79.2% of 22,583 source symbols), and the
    876,081 alternate declarations and 1,842 non-line pin graphics either imported or
    refused with a finding naming them.

      *Sufficiency evidence for the columns' existence, and import-stage grading uses it:
      non-empty on 98.5%, 98.4%, 96.6%, 95.0% and **79.2%** of 22,583 source symbols. All
      five properties are **present** at or near 100%, so a presence-graded condition would
      be satisfied by 766 empty datasheets and 4,706 empty footprint bindings (§11).*

39. **[NATIVE]** **The authored board outline is the board's, and no footprint changes it** (§3.11,
    §4.13). Owner-directed: *"a footprint should never modify a board outline. edge
    violations sould be set by DRC and trigger warnings."*

    - **Place, move and remove an edge connector** — one of the 92 card-edge footprints —
      and the **authored board outline is byte-identical before and after each operation**,
      as is the **fabrication profile** emitted from it. Three operations, not one: a merge
      that happens on placement may also happen on move.
    - **The DRC warning follows condition 30's LIFECYCLE, not a "visible throughout"
      rule.** An earlier wording required an applicable warning to remain visible across
      all three operations, which would demand a **stale warning after the connector is
      removed** — the opposite of condition 30's requirement that the warning clear when
      the cause does. The warning is raised while the connector crosses the edge, **clears
      when it is moved clear, and is absent after removal.**
    - The footprint's copper crossing the board edge is a **reportable violation a designer
      may knowingly accept** — not geometry the library imposes, and not an error that
      blocks the design.
    - **Negative control:** an implementation whose placement resolver merges
      footprint-contributed geometry into the outline **fails**, even if the resulting
      outline looks correct — the defect is that the library wrote to the board's
      authority, and a correct-looking result is the case most likely to pass a visual
      check.
    - **This condition does not decide what a footprint may carry.** The card-edge and
      cut-out cohorts stay reserved under §8 H-14; it grades only that the outline is not
      modified.

**Not accepted as evidence:** the design record §3I prototype figures as originally
stated. §5.2 supersedes them with a decomposed re-measurement, and §5.2's own
figures are a hypothesis for condition 9 to test on the candidate, not its result.

---

