# IPC-7351 surface-mount land patterns — Datum conformance note

**Provenance: KNOWLEDGE EXTRACTION, no source text held.** This note is a
different provenance class from `IPC_2578_BOM_AML.md` and
`GERBER_X2_LAYER_FUNCTIONS.md`, which were written against a full text in
`source/`. **No IPC-7351 document is held in this folder.** IPC sells this
standard; acquiring and retaining its text is a PM029-class rights question that
has not been decided (see the register's provenance cautions). At owner
instruction (2026-12-01) this note records the **factual framework** of
IPC-7351 — its naming grammar, density-level model, and the land-pattern
computation model — from established public knowledge, and maps that framework
onto what Datum's engine actually implements. Every place where a specific
numeric value could not be checked against a held source is flagged as such.

Treat this note as **REFERENCE**, not a licensed adoption and not a
source-backed extraction. A requirement that needs exact IPC-7351 goal-table or
tolerance values must either cite the held implementation constants below (which
are facts about Datum's code, not about the standard) or trigger acquisition of
the actual document.

Revision scope: Datum's generators declare themselves **IPC-7351B**
(`crates/engine/src/pool/ipc_footprint.rs:13-14`,
`IPC_7351_REVISION = "B"`). IPC-7351C exists; nothing here is claimed against it.

## What IPC-7351 is

IPC-7351, *Generic Requirements for Surface Mount Design and Land Pattern
Standard*, defines how to derive a **land pattern** — the **copper land
geometry** and its **courtyard** envelope — from a surface-mount component's
dimensions. Its two load-bearing ideas are:

1. **Three density levels**, trading board area against solder-joint robustness
   and assembly yield.
2. A **fillet-goal model**: the land is the component termination plus a
   deliberate solder-fillet allowance at the toe, heel and side, combined with
   the statistical spread of the component, fabrication and placement
   tolerances.

The standard also defines a **naming convention** so that a footprint's name
encodes the package family, body size, height and density level.

## Density levels

IPC-7351 defines three environments. Each is named two ways in the literature —
a **Level letter** and a **density word** — and the naming convention uses a
third single-letter suffix. All three refer to the same three cases:

| Level | density word | name suffix | intended use | land size |
|---|---|---|---|---|
| Level A | Maximum (Most) | `M` | wave/high-reliability, max fillet | largest |
| Level B | Nominal (Median) | `N` | general reflow, balanced | medium |
| Level C | Minimum (Least) | `L` | high-density/fine-pitch, min fillet | smallest |

**Datum's encoding.** The engine enum is `IpcDensityLevel { Most, Nominal, Least }`
(`ipc_footprint.rs:20-24`), and it emits the **Level letter** `A`/`B`/`C` as the
density code (`ipc_footprint.rs:26-33`), *not* the naming-convention suffix
`M`/`N`/`L`. See deviation 1.

## The fillet-goal model (toe / heel / side)

A land is the component termination enlarged by three independent solder-fillet
goals, one per edge:

- **Toe (`JT`)** — outward, away from the body (the heel-to-toe direction's
  outer end).
- **Heel (`JH`)** — inward, toward the body.
- **Side (`JS`)** — across the lead width. May be **negative** at the tightest
  density (the land is narrower than the lead, which is a legitimate
  high-density choice).

IPC-7351 assembles these into three land dimensions using the component's
minimum/maximum envelope and a root-sum-square of the tolerances:

```
Zmax = Lmin + 2·JT + √(CL² + F² + P²)     outer toe-to-toe span
Gmin = Smax − 2·JH − √(CS² + F² + P²)     inner heel-to-heel gap
Xmax = Wmin + 2·JS + √(CW² + F² + P²)     land width
```

where `L` is the overall component length (lead tip to lead tip), `S` the inner
lead-to-lead distance, `W` the lead width; `CL/CS/CW` their tolerances; `F` a
fabrication allowance and `P` a placement allowance. The individual land length
and the land-center spacing then follow from `Zmax` and `Gmin`. A rounding
("round-off") step snaps the result to a manufacturable grid.

**This RMS-tolerance form is the standard's model, stated here for reference.**
Datum does **not** implement it in this form yet — see deviation 2.

## Naming convention

IPC-7351 names a footprint `<FAMILY><dimensions><density>`. Two canonical
shapes, widely republished and used verbatim by other EDA tools:

- **Two-terminal chip:** `RESC1608X55N`
  - `RESC` family prefix (resistor chip; `CAPC` capacitor, `INDC` inductor,
    `DIOC` diode, `FUSC` fuse, …).
  - `1608` body size, each pair in tenths of a millimetre → 1.6 mm × 0.8 mm.
  - `X55` maximum height 0.55 mm.
  - `N` density suffix (here Nominal).
- **Gull-wing (SOIC/SOP etc.):** `SOIC127P600X175-8N`
  - `SOIC` family.
  - `127P` pitch 1.27 mm (`P` = pitch designator; value in hundredths of a mm).
  - `600` overall lead span 6.00 mm.
  - `X175` body height 1.75 mm.
  - `-8` pin count.
  - `N` density suffix.

Datum does not emit this grammar; see deviation 3.

## How Datum implements it — mapping onto `ipc_footprint.rs`

Datum ships a real IPC-7351B slice today: two-terminal chip and SOIC generators
that write through the journaled mutation path, have proposal twins, are exposed
over MCP (`datum.library.generate_ipc7351b_soic`,
`datum.proposal.generate_ipc7351b_soic`, and chip aliases), and are validated by
a round-trip basis check. The authoritative source model is the
`IpcFootprintBasis` struct (`ipc_footprint.rs:99-119`), stamped onto every
generated footprint as `ipc_basis` and echoed into `standards_basis`.

### Fillet goals Datum actually uses

All values are **facts about Datum's code**, in nanometres as stored, converted
to mm for reading. From `ipc_footprint.rs`:

**Chip** (`chip_j_values`, lines 35-53):

| Level | `JT` (toe) | `JH` (heel) | `JS` (side) |
|---|---|---|---|
| A / Most | 0.55 mm | 0.45 mm | 0.05 mm |
| B / Nominal | 0.35 mm | 0.35 mm | 0.00 mm |
| C / Least | 0.15 mm | 0.25 mm | −0.05 mm |

**Gull-wing / SOIC** (`gull_wing_j_values`, lines 55-73): **identical triple** to
the chip table above.

**Courtyard excess** added around the land+body envelope (`courtyard_excess_nm`,
lines 75-81): A 0.50 mm, B 0.25 mm, C 0.10 mm.

**Confidence.** The courtyard-excess values (0.50 / 0.25 / 0.10 mm) and the
gull-wing toe/heel goals are **consistent with widely-republished IPC-7351B
values** — but this is NOT verified against a held source (extract-only). The
published gull-wing **side** goals are commonly given as roughly 0.05 / 0.03 /
0.01 mm, which does **not** match Datum's 0.05 / 0.00 / −0.05 mm; and whether
IPC-7351B's **chip** (rectangular end-cap) goal table matches the gull-wing
triple Datum reuses is **not established here**. These are flagged items, not
confirmations — see deviations 2 and 4.

### Land geometry Datum computes

For the two-terminal chip (`ipc_footprint.rs:167-182`):

```
pad_length = terminal_length + JT + JH
pad_width  = terminal_width  + 2·JS
pad_center_x = (body_length + JT − JH) / 2
courtyard = pad/body envelope + courtyard_excess
```

SOIC is the same goal arithmetic applied per lead row, with the row center
derived from the lead span (`ipc_footprint.rs:300-312`).

This is a **nominal-dimension** model: the component's single terminal/body
dimension plus the fillet goals. It carries **no** `√(CL²+F²+P²)` tolerance
term, no separate fabrication or placement allowance, and no round-off step. It
is the IPC fillet-goal *intent* without the IPC statistical *envelope*.

### Validation

`library_graph_diagnostics_ipc.rs` re-derives geometry from the stored
`ipc_basis` and checks the persisted footprint against it. Real finding codes:
`invalid_ipc_footprint_basis`, `ipc_basis_standards_mismatch`,
`ipc_basis_geometry_mismatch`, `ipc_basis_process_policy_mismatch`. This makes a
footprint's IPC basis a checkable, drift-detectable property rather than a label.

## Datum deviations, recorded as deliberate rather than drift

1. **Density code letter.** Datum emits the **Level letter** `A`/`B`/`C`
   (`ipc_footprint.rs:26-33`) as the density code and in generated names. The
   IPC-7351 *naming convention* uses the suffix `M`/`N`/`L`. Datum's footprint
   names (`CHIP-<metric>_IPC7351B_<A|B|C>`, `ipc_footprint.rs:259-265`) are
   therefore Datum names, not IPC-convention names.
2. **Nominal model, not the RMS-tolerance model.** Datum computes
   `terminal + JT + JH` from nominal dimensions. It does not implement
   `Zmax/Gmin/Xmax` with `√(CL²+F²+P²)`, fabrication/placement allowances, or
   round-off. A land generated by Datum satisfies the fillet-goal *direction* but
   is **not** a full IPC-7351 statistically-derived land. Any "IPC-7351
   compliant" claim must say so.
3. **No IPC naming grammar.** Datum does not emit `RESC1608X55N` /
   `SOIC127P600X175-8N` form names. The `IPC_NAMING_DRIFT` diagnostic surface
   named in `docs/IPC_FOOTPRINT_SYSTEM.md` is a target, not an implemented check.
4. **Fillet-goal tables unverified against source.** The chip and gull-wing
   tables are identical in Datum and the side goals diverge from commonly-cited
   IPC-7351B values (see Confidence, above). Whether this is correct or a
   placeholder cannot be settled without the held document.
5. **Two package families only.** Two-terminal chip and SOIC (gull-wing) are
   implemented. QFP, QFN, BGA, SOT, DFN and the rest of the IPC-7351 family are
   target work (`docs/IPC_FOOTPRINT_SYSTEM.md`).

## Sections cited by Datum requirements

Per this folder's rule that a standard is adopted only when something cites a
part of it, not a designation. **Nothing here is ADOPTED** — no source is held
and no requirement derives on an IPC-7351 *section*. Current relationships are
to Datum's own implementation and product direction, not to the document:

| consumer | relationship |
|---|---|
| `crates/engine/src/pool/ipc_footprint.rs` | implements the density-level + fillet-goal model above; owns the goal constants |
| `crates/engine/src/pool/library_graph_diagnostics_ipc.rs` | validates a footprint against its stored `ipc_basis` |
| `docs/IPC_FOOTPRINT_SYSTEM.md` | product direction: generation, validation, deviation tracking, import audit; names IPC-7351B/7352 as the land-pattern semantics basis |
| `research/ipc-compliance/IPC_COMPLIANCE_RESEARCH.md` | the prior research basis cited by the footprint system doc |

If a requirement comes to rest on an exact IPC-7351 **section or goal table**,
that is the trigger to acquire the actual document under a PM029-class rights
determination and promote this note from knowledge-extraction to
source-extraction.
