# Factory-default pad margins (mask +0.050 mm / paste −0.025 mm) — research findings

**This is a research / findings document, not a decision record.** It gathers
primary and first-party-fabricator source data to answer whether a proposed
factory-default margin profile satisfies the documented rules of IPC-2221 and
IPC-7525C. It makes no governance claim, adopts nothing, and stamps no
acceptance. The owner's decision criterion is restated below and evaluated
against sources; the verdict section says precisely what Datum must *check*, not
what Datum must *adopt*.

**Placement note.** Written under `docs/standards/notes/` rather than as a
sibling of the EXTRACT-ONLY conformance notes in `docs/standards/`. The README
charter requires each conformance note to cover **one** standard, stated
**positively**. This document deliberately spans IPC-2221, IPC-7525C and
fabricator process data and draws a cross-standard conclusion, so it cannot live
as a single-standard positive-scope note. The `notes/` subfolder keeps research
distinct from the conformance notes without violating that charter.

---

## 1. The question and the proposed profile

The owner proposes a factory-default margin profile for **ordinary
copper-defined (NSMD-style) surface-mount pads**:

| margin | proposed default | direction |
|---|---|---|
| solder **mask** expansion | **+0.050 mm per edge** | outward (opening wider than copper) |
| solder **paste** contraction | **−0.025 mm per edge** | inward (aperture smaller than copper) |

**Acceptance criterion (owner).** Adopt these as factory defaults ONLY IF the
resulting openings are shown to meet the documented rules of **IPC-2221**
(solder-mask / clearance) and **IPC-7525C** (stencil / paste) for the selected
fabrication process. Two concerns were raised and are the subject of this
document:

1. A +0.050 mm expansion per edge on two adjacent pads consumes 0.100 mm of the
   copper gap, so it can pass a single-pad check yet leave too thin a
   solder-mask web between neighbours.
2. A fixed −0.025 mm paste contraction ignores stencil foil thickness, which
   IPC-7525C makes the governing variable through the area-ratio and
   aspect-ratio release rules.

### Source-priority and verification posture

The full IPC standards (IPC-2221, IPC-7525C) are **paywalled**; this document
could not reach their exact clause text. Every number below is tagged:

- **[SPEC]** — a formula or threshold that the standard owns, confirmed by
  multiple independent secondary descriptions of that standard (the formula
  itself is standard geometry; the 0.66 / 1.5 thresholds are the near-universally
  republished IPC-7525 values). The clause text was **not** read first-hand.
- **[FAB]** — a concrete number published by a named fabricator on its own
  design-rule page. Primary **for that fabricator's process**, not a general
  spec value.
- **[DFM]** — a widely-cited industry/DFM figure with no single owning source;
  corroborating, not authoritative.
- **[UNVERIFIED]** — could not be confirmed against any owning source.

This matches the repo's existing EXTRACT-ONLY notes
(`docs/standards/IPC_2221_SOLDER_MASK.md`,
`IPC_7525_STENCIL_DESIGN.md`), which hold **no** source text and flag their
entire numeric content as unverified against a held document. Those notes were
read first; their area-ratio formula and 0.66 / 1.5 thresholds agree with the
sources gathered here.

---

## 2. Concern (1) — solder-mask web between neighbouring openings

### 2.1 What IPC-2221 actually specifies

IPC-2221 does **not** publish a fixed universal minimum mask-dam width. It
governs **conductor spacing under solder mask by voltage** and leaves the
finished web/dam minimum to the product design and the fabricator's capability.
The spacing figures attributed to IPC-2221/IPC-2222 are 0.13 mm (5 mil) for
0–30 V, 0.25 mm (10 mil) for 31–100 V, 0.38 mm (15 mil) for 101–170 V — these
are **conductor-spacing-under-mask** values, not dam widths. **[SPEC / DFM]**
([electronics.org IPC-2221B Appendix A download](https://www.electronics.org/media/6729/download),
[AtlasPCB solder-mask-dam page](https://www.atlaspcb.com/blog/pcb-solder-mask-dam-design-rules-dfm/))

Consequence: the hard web-width number the acceptance test needs is **not an
IPC-2221 number**. It is a fabricator-process number. IPC-2221's role is the
qualitative rule — the mask must maintain insulation over the minimum conductor
spacing even under worst-case registration — which is exactly the rule that a
too-thin web violates. This agrees with the existing
`IPC_2221_SOLDER_MASK.md` note, which lists "No web/dam minimum check" as a
known Datum gap (deviation 3, lines 72–74).

### 2.2 Eurocircuits' own published numbers (first-party fabricator)

Eurocircuits publishes its solder-mask design rules with named parameters.
Values below are quoted exactly from their page, in mm. **[FAB]**
([Eurocircuits soldermask guidelines](https://www.eurocircuits.com/technical-guidelines/pcb-design-guidelines/soldermask/))

| parameter | meaning | DI (direct-imaged: green/black/red/blue) | PI (photo-imageable: white/transparent) |
|---|---|---|---|
| **MAR** — mask annular ring | mask-edge-to-copper-pad-edge clearance (= mask expansion per edge) | **0.030** | 0.100 |
| **MSM** — mask segment | the mask **web between adjacent openings** | **0.075** | 0.130 |
| **MOC** — mask overlap clearance | mask opening to adjacent copper track/plane | 0.060 | 0.090 |
| **PP** — pad to pad | required **copper** gap when a web is wanted between pads | **0.135** | 0.330 |
| min soldermask opening | — | 0.40 | 0.40 |

**Correction to the concern as framed.** The owner's note described "a 0.030 mm
minimum mask dam … and ≥0.075 mm mask between openings." Eurocircuits' own
terminology maps these differently: **0.030 mm is the MAR — the mask-to-copper
clearance (expansion)**, not the dam; **0.075 mm is the MSM — the dam/web
between openings.** Both numbers are confirmed from Eurocircuits' own page;
only the labelling in the concern was crossed. The ≥0.075 mm web figure is the
one that matters for concern (1), and it is confirmed. **[FAB]**

**Corroboration from other fabricators** (all **[DFM]**/**[FAB]**, labelled
per-process, from the AtlasPCB "minimum dam widths by technology" table):
standard LPI 0.10 mm (4 mil); advanced LPI / direct-imaged 0.075 mm (3 mil);
premium LPI 0.05 mm (2 mil); dry film 0.075 mm (3 mil). Class-based DFM figures
commonly cited: IPC Class 2 web ≈ 0.10 mm (4 mil), IPC Class 3 web ≈ 0.076 mm
(3 mil). The 0.075 mm direct-imaged-green web is therefore not a Eurocircuits
peculiarity; it is a representative advanced-process minimum.
([AtlasPCB](https://www.atlaspcb.com/blog/pcb-solder-mask-dam-design-rules-dfm/),
[protoexpress DFM rules](https://www.protoexpress.com/kb/dfm-rules/))

### 2.3 The per-opening check passes; the web check can fail

A single NSMD opening with +0.050 mm expansion per edge is checked against the
**MAR minimum** (0.030 mm DI green). 0.050 ≥ 0.030, so the single-pad clearance
check **passes comfortably** — in fact the proposed default is *more* generous
than Eurocircuits' own default expansion of 0.030 mm. **[FAB]**

The neighbour check is different. For two adjacent pads with **copper gap `G`**
and expansion `e` per edge, the **finished (drawn) mask web** is:

```
web = G − 2·e
```

With `e = 0.050 mm`, `web = G − 0.100 mm`. Requiring `web ≥ MSM`:

| process | MSM (web min) | min copper gap G to hold the web at e = 0.050 |
|---|---|---|
| DI green (Eurocircuits) **[FAB]** | 0.075 mm | **G ≥ 0.175 mm** |
| PI white (Eurocircuits) **[FAB]** | 0.130 mm | G ≥ 0.230 mm |
| IPC Class 2 DFM **[DFM]** | 0.10 mm | G ≥ 0.200 mm |
| IPC Class 3 DFM **[DFM]** | 0.076 mm | G ≥ 0.176 mm |

**The owner's worked example confirmed.** A 0.150 mm copper gap with +0.050 mm
expansion gives `web = 0.150 − 0.100 = 0.050 mm`. That is below the 0.075 mm DI
green MSM, so it **fails** the mask-web rule even though every single-pad MAR
check passes.

**Threshold.** For ordinary DI green direct-imaged mask, the +0.050 mm default
starts to fail the web rule when the **copper pad-to-pad gap drops below
≈0.175 mm**. (Eurocircuits encodes the same physics as its own `PP` = 0.135 mm
copper gap, which assumes *their* smaller 0.030 mm MAR: 0.135 − 2·0.030 = 0.075
= MSM. The proposed 0.050 mm expansion, being larger, pushes the required copper
gap up to 0.175 mm.) **[FAB]**

**Registration caveat.** The web figures above are the *drawn/finished* web. The
mask layer has imaging and mask-to-copper registration tolerance, so a fabricator
may require a larger **drawn** gap than the bare MSM to guarantee the finished
web under worst-case misregistration (AtlasPCB's "Gerber-drawn" column adds
2× the registration budget to the dam). A per-edge expansion default that is
validated only against the nominal web will still be optimistic by the
registration budget. **[DFM]**

### 2.4 Conclusion on concern (1)

A **per-opening (single-pad) mask check is not sufficient.** It validates MAR
and passes for any expansion ≥ the fabricator's MAR minimum, which +0.050 mm
always does. The failure mode — a sliver web between neighbours — is only
visible to a **neighbour-pad (mask-web / MSM) check** that evaluates
`G − 2·e` against the selected process's minimum segment width (and ideally
against the registration-inflated drawn minimum). Datum's existing IPC-2221 note
already records that this check does not exist today.

---

## 3. Concern (2) — paste aperture release (IPC-7525C area / aspect ratio)

### 3.1 The spec rules

IPC-7525 exists in revision **C (IPC-7525C, published November 2021)**, which
supersedes IPC-7525B (2011); the "C" revision the owner named is real.
**[SPEC]** ([IPC shop — IPC-7525 Rev C](https://shop.ipc.org/ipc-7525/ipc-7525-standard-only/Revision-c/english),
[standards.ie IPC-7525C:2021](https://shop.standards.ie/en-ie/standards/ipc-7525c-2021-574516_saig_ipc_ipc_3201543/)).
It is a **guideline** standard ("no single set of design rules can be
established"; three performance classes), which is why §1.1 stresses that
printing conditions vary — the ratios are the portable governing rule. **[SPEC]**

**Area ratio (AR)** = aperture opening area ÷ aperture wall area. **[SPEC]**
([pcbsync IPC-7525](https://pcbsync.com/ipc-7525/),
[yinhaismt aspect vs area ratio](https://yinhaismt.com/SMT-Stencil-Aspect-Ratio-vs-Area-Ratio-What-PCB-Designers-Need-to-Know-id08077725.html))

```
Rectangular aperture, length L, width W, foil thickness T:
    AR = (L · W) / ( 2 · (L + W) · T )

Square aperture side W:          AR = W / (4·T)
Circular aperture diameter D:    AR = D / (4·T)
```

**Aspect ratio** = aperture width ÷ foil thickness = `W / T`. Applied to narrow
(fine-pitch) rectangular apertures. **[SPEC]**

**Recommended minimum thresholds** (the canonical, near-universally republished
IPC-7525 values; matches the repo's existing `IPC_7525_STENCIL_DESIGN.md`):
**[SPEC]**

- **Area ratio ≥ 0.66** — below it, paste clings to the aperture walls and
  transfer efficiency collapses. (≥ 0.75 preferred for fine-pitch.)
- **Aspect ratio ≥ 1.5.**

Area ratio is the primary gate for all shapes; aspect ratio is the secondary
gate for elongated apertures. Both depend on foil thickness `T`, so a fixed
per-edge contraction cannot be evaluated without `T`.

### 3.2 Worked numbers for a −0.025 mm per-edge contraction

Contraction reduces each aperture dimension by `2·0.025 = 0.050 mm` relative to
the copper land. Representative foil thickness **T = 0.100 mm (4 mil)**, with
T = 0.075 mm (3 mil) and T = 0.127 mm (5 mil) shown to expose the thickness
dependence.

**Square / round aperture, AR = (aperture side) / (4·T).** Solve AR ≥ 0.66 for
the minimum aperture side, then add back the 0.050 mm contraction to get the
minimum **copper** land:

| foil T | min aperture side for AR ≥ 0.66 | → min copper land (side + 0.050) |
|---|---|---|
| 0.075 mm (3 mil) | 0.198 mm | **≈ 0.248 mm** |
| 0.100 mm (4 mil) | 0.264 mm | **≈ 0.314 mm** |
| 0.127 mm (5 mil) | 0.335 mm | **≈ 0.385 mm** |

So at a 4 mil foil, the −0.025 mm default is safe only for square/round lands
whose copper side is **≥ ~0.31 mm**; thicker foil raises that floor, thinner
foil lowers it.

**Aspect-ratio gate (narrow apertures), W/T ≥ 1.5.** Minimum aperture width
0.113 / 0.150 / 0.191 mm at T = 0.075 / 0.100 / 0.127 mm; add 0.050 mm for the
copper land width (0.163 / 0.200 / 0.241 mm). For a fine-pitch lead land at a
4 mil foil, a land width below ~0.20 mm fails aspect ratio after the −0.025 mm
contraction. For most apertures the **area-ratio gate binds first** (it demands a
larger feature), so AR ≥ 0.66 is the governing check.

**Representative parts at T = 0.100 mm (illustrative land sizes; shapes
rectangular unless noted):** **[DFM]** land dimensions, **[SPEC]** arithmetic

| part / land | copper land ≈ | aperture after −0.025/edge | AR | pass AR ≥ 0.66? |
|---|---|---|---|---|
| 0402 chip land | 0.50 × 0.60 mm | 0.45 × 0.55 | 1.24 | PASS |
| 0201 chip land | 0.25 × 0.30 mm | 0.20 × 0.25 | 0.56 | **FAIL** |
| 01005 chip land | 0.17 × 0.20 mm | 0.12 × 0.15 | 0.33 | **FAIL** |
| 0.4 mm-pitch QFN perimeter land | 0.24 × 0.65 mm | 0.19 × 0.60 | 0.72 | PASS (marginal) |
| 0.3 mm round BGA land | Ø0.30 mm | Ø0.25 | 0.625 | **FAIL** |

(Land sizes are representative DFM values, not IPC goal-table values; the AR
column is the spec formula applied to them.)

### 3.3 Conclusion on concern (2)

A fixed −0.025 mm per-edge contraction has **no fixed pass/fail** — IPC-7525C
makes release a function of aperture size **and** foil thickness. At a typical
4 mil (0.100 mm) foil it is safe for ~0402 and larger, becomes **marginal around
0.3–0.32 mm** features, and **fails** for 0201, 01005, sub-0.3 mm BGA balls and
fine-pitch leads narrower than ~0.2 mm. The only correct test is to compute
area ratio (and aspect ratio for narrow apertures) from the actual aperture and
the actual stencil thickness and gate on ≥ 0.66 (and ≥ 1.5). A board-/process-
level stencil-thickness input is a prerequisite; Datum has none today
(`IPC_7525_STENCIL_DESIGN.md` records this as the central gap — paste is a bare
caller input bound to no standard).

---

## 4. Verdict on the acceptance criterion

**Neither default is unconditionally compliant. Both pass the trivial
single-feature check and require a second, context-aware check to satisfy
IPC-2221 and IPC-7525C.** Precisely:

**Mask +0.050 mm/edge.**
- Passes the per-opening clearance (MAR) rule for any ordinary process — it
  exceeds Eurocircuits' DI green MAR minimum of 0.030 mm and is more generous
  than Eurocircuits' own default expansion. **[FAB]**
- Does **not** satisfy IPC-2221's "maintain insulation over minimum spacing"
  intent by itself, because IPC-2221 fixes no web number and the governing
  minimum is a fabricator value (DI green MSM = 0.075 mm **[FAB]**). The default
  **fails the mask-web rule when the copper pad-to-pad gap is below ≈0.175 mm**
  (DI green); the owner's 0.150 mm example fails (0.050 mm web < 0.075 mm).
- **Required design-time check:** a **neighbour-pad mask-web check** evaluating
  `copper_gap − 2·expansion ≥ process MSM`, per selected process, ideally with
  the fabricator's registration budget added to the drawn minimum. A per-opening
  check alone is insufficient.

**Paste −0.025 mm/edge.**
- Satisfies IPC-7525C release only for apertures large enough, at the chosen
  foil thickness, to keep **area ratio ≥ 0.66** and **aspect ratio ≥ 1.5**.
  **[SPEC]** At a 4 mil foil it holds for ~0402 and up and **fails** for 0201 /
  01005 / sub-0.3 mm BGA / fine-pitch leads.
- **Required design-time check:** a **paste area-ratio and aspect-ratio check
  against the actual stencil foil thickness**, which first requires introducing a
  board-/process-level stencil-thickness input.

**Bottom line for the owner's criterion.** The two values are *reasonable
defaults* — the mask expansion is conservative on the single-pad axis, and the
paste contraction is fine for mainstream (≥0402) geometry at a standard foil —
but "meet the documented rules for the selected fabrication process" cannot be
established from the two numbers alone. Compliance is a property of **(default
value) + (neighbour mask-web check) + (paste area/aspect-ratio check vs foil
thickness) + (selected process parameters)**. Datum must gain both checks and a
stencil-thickness input before the defaults can be said to pass IPC-2221 and
IPC-7525C rather than merely pass a per-feature sanity check. Both missing
checks are already named as gaps in the repo's existing conformance notes.

---

## 5. Source list

Primary / first-party:
- IPC-7525C:2021, *Stencil Design Guidelines*, Rev C, Nov 2021 (paywalled;
  revision existence confirmed): [IPC shop](https://shop.ipc.org/ipc-7525/ipc-7525-standard-only/Revision-c/english),
  [standards.ie](https://shop.standards.ie/en-ie/standards/ipc-7525c-2021-574516_saig_ipc_ipc_3201543/)
- IPC-2221B Appendix A (public excerpt): [electronics.org](https://www.electronics.org/media/6729/download)
- Eurocircuits solder-mask design rules (first-party fabricator, exact MAR/MSM/
  MOC/PP values): [eurocircuits.com](https://www.eurocircuits.com/technical-guidelines/pcb-design-guidelines/soldermask/)

Secondary / DFM corroboration (clearly non-authoritative):
- Area/aspect-ratio formulas and 0.66 / 1.5 thresholds: [pcbsync.com/ipc-7525](https://pcbsync.com/ipc-7525/),
  [yinhaismt.com](https://yinhaismt.com/SMT-Stencil-Aspect-Ratio-vs-Area-Ratio-What-PCB-Designers-Need-to-Know-id08077725.html),
  [venture-mfg.com](https://www.venture-mfg.com/stencil-design-rules-fine-pitch-bga/)
- Mask-dam widths by process / class: [atlaspcb.com](https://www.atlaspcb.com/blog/pcb-solder-mask-dam-design-rules-dfm/),
  [protoexpress.com DFM rules](https://www.protoexpress.com/kb/dfm-rules/)

Repo notes read and reconciled (EXTRACT-ONLY, no source text held):
`docs/standards/IPC_2221_SOLDER_MASK.md`,
`docs/standards/IPC_7525_STENCIL_DESIGN.md`,
`docs/standards/IPC_7351_LAND_PATTERNS.md`,
`docs/standards/README.md`.

**Verification limits.** Neither IPC-2221 nor IPC-7525C clause text was read
first-hand (both paywalled). The area-ratio formula is standard geometry and the
0.66 / 1.5 thresholds are the canonical republished IPC-7525 values, but exact
clause numbers, rounding and per-class exceptions are **[UNVERIFIED]** against a
held document. The Eurocircuits MAR/MSM/PP numbers are first-party for that
fabricator and should not be read as universal spec minimums.
