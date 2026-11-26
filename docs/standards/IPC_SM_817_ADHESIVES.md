# IPC surface-mount adhesive standards — Datum conformance note

**This note exists to record a NEGATIVE finding and stop it being re-researched.**
Per this folder's opening instruction — *"Agents: read this folder before
searching the web for a standard"* — the question "what does the governing
standard require of an adhesive deposit?" is answered here and needs no further
web search.

Consulted 2026-11-24 at owner instruction. **No document was acquired** and
nothing is held in `source/`.

## Finding 1 — every IPC adhesive standard is out of active revision

From IPC's own document revision table at `electronics.org`, columns
*Product ID | Document Name | Responsible Committee | Status | DoD*:

| designation | title | revision | status |
|---|---|---|---|
| IPC-SM-817 | General Requirements for Dielectric Surface Mounting Adhesives | Rev A 12/14; Orig. 11/89 | **No Longer Maintained\*** |
| IPC-3406 | Guidelines for Electrically Conductive Surface Mount Adhesives | Orig. 7/96 | **No Longer Maintained\*** |
| IPC-3408 | General Requirements for Anistropically Conductive Adhesive Films (IPC's own title carries this spelling) | Orig. 11/96 | **No Longer Maintained\*** |

**No replacement or superseding document is named for any of the three.**

IPC's definition of the status, quoted exactly: *"Indicates that the document is
not expected to be in revision at this time. Documents may be taken out of this
status in the future if a committee decides to revise or reaffirm the document."*

**What this does and does not establish.** It establishes that there is no
maintained IPC standard governing surface-mount adhesives — dielectric,
conductive or anisotropic. It does **not** establish that adhesives are unused,
and IPC states **no reason** for the status.

**Attribution of the causal claim.** The project owner's engineering judgement,
recorded as such: SMT, reflow and solder-paste chemistry improved, and the extra
adhesive-application stage became a costly obsolete step. The steward's research
is **consistent** with this — adhesive persists mainly for mixed-technology
boards passing through a wave bath, while double-sided pure-SMT uses two reflow
passes and dense mixed boards favour selective soldering — but those sources are
vendor and contract-manufacturer guides, not a survey, and **IPC's status note
supplies no cause.** The judgement is the owner's, not a sourced finding.

## Finding 2 — NARROWED 2026-11-25: the standard's STRUCTURE shows no geometry section; what its sections REQUIRE was never read

**The earlier heading read "the standard specifies NO deposit geometry," and that
over-claimed against this note's own caveat below.** No document was acquired,
nothing is held in `source/`, and **only headings were read.** A complete table of
contents can establish that the standard has no geometry SECTION. It cannot
establish what the sections it does have require.

**So DBV2-R32's geometry-only record is a PROJECT DECISION informed by the
standard's structure, not a derivation from the standard.** That is a weaker and
correct basis. Narrowed at the owner's instruction after `visual-refinement`
over-read this note in the DBV2 spec; the limit was stated here and the spec text
went past it.

### Original finding, retained with its scope now explicit

IPC-SM-817A (December 2014, supersedes IPC-SM-817 November 1989) — complete
requirements structure, from its freely published table of contents. **The
requirement VALUES were not read; only headings.**

| section | requirements |
|---|---|
| 1.2, 1.2.1 | Adhesive Classification; Adhesive Cure System |
| 3.2 General | Workmanship; General Design Considerations; Compatibility; Shelf Life; Degree of Fineness; Color & Opaqueness |
| 3.3 Physical | Viscosity; Working Time; Spread/Slump; Shear Strength |
| 3.4 Chemical | Cure; Resistance to Solvents; Hydrolytic Stability/Aging |
| 3.5 Electrical | Dielectric Strength; Dielectric Constant; Dissipation Factor |
| 4.5 Test Procedures | Degree of Fineness; Viscosity; Shear Strength; Spread/Slump; Resistance to Solvents; Dielectric Strength; Dielectric Constant; Dissipation Factor; Volume Resistivity; Surface Resistivity |

**There is no section on deposit volume, diameter, height, location, dispense
order, or recording deposit geometry in CAD data or on an assembly drawing.**
Application method appears only as a classification of the material (pin
transfer, syringe, screening/stencilling), and cure as a classification (heat —
IR, convection, conduction — versus UV or visible light, with or without
secondary cure).

**Consequence for Datum, and it is the useful half of this note.** Everything
IPC-SM-817A specifies is a **material qualification** property, qualified by the
adhesive supplier and selected per project and process. **None of it is footprint
data.** The division:

| parameter class | belongs to |
|---|---|
| deposit geometry — where the dot goes and how big | the footprint: `{ uuid, face, center, diameter_nm }` |
| viscosity, working time, shear strength, cure system, shelf life, dielectric properties | a process / material basis selected per project — Datum already carries `Footprint.process_basis: Option<ProcessBasisSelector>` |

Corroborated independently by the output format: Gerber X2's `.FileFunction`
value `Glue,(Top|Bot)` is defined as *"Glue spots to fix components prior to
soldering"* — discrete located deposits, not a drawing surface. See
`GERBER_X2_LAYER_FUNCTIONS.md`.

## Acquisition disposition — NOT RECOMMENDED

**No acquisition is proposed.** IPC-SM-817A is sold by IPC and the ANSI webstore;
it is out of active revision; and its content is material qualification, which is
an adhesive supplier's concern against their own datasheet, not Datum's. Datum
needs no numeric value from it.

**This would change** only if Datum came to validate adhesive material selection
rather than record deposit geometry. Nothing on the roadmap does.

## Sections cited by Datum requirements

| requirement | cites |
|---|---|
| **DBV2-R30** | the IPC revision-table status rows above, as evidence for the legacy classification of adhesive-bearing assets |
| **DBV2-R32** | IPC-SM-817A §3.2–§3.5 as a whole: the absence of any geometric requirement is what confines the footprint record to geometry |
