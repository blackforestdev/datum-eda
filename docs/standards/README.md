# Standards register

**Agents: read this folder before searching the web for a standard.** Datum's
standards research is kept here permanently. If a standard is listed below, its
extracted content is already in this folder — in `source/` if the full text was
obtained, and in a Datum conformance note if it has been worked through.

**Do not re-fetch the revision and material already held here.** Obtaining a
NEWER revision, or material a register row marks as missing, is **new
acquisition** — legitimate, and registered per the procedure at the end of this
file. Two register rows (IEC 61360-4 class content, JEDEC JEP95) flag material
that is still needed. And do not cite a standard by designation alone: a
designation shapes no data. Cite the section.

This folder exists because the same standards were fetched repeatedly by
successive agents, each returning designation-level summaries, and each
extraction was discarded when its session ended. The three files now in
`source/` are the surviving remnant of one such round; the original PDFs were
already lost to temp cleanup before they could be stored.

## What is tracked and what is not

| path | tracked | why |
|---|---|---|
| `README.md` (this register) | yes | Datum work product |
| `*.md` conformance notes | yes | Datum work product: extracted vocabulary, mappings, deviations |
| `source/` | **no — gitignored** | paid third-party standard texts; this GitHub repo is PUBLIC |

`source/` is withheld from the public repo, not from the project. It is a real
directory in the working tree: any agent or tool operating in this repo can read
it. Only publication is prevented. `source/SHA256SUMS` is the integrity record
for what is held.

**Repository visibility supplies no permission to distribute.** These texts are
unlicensed regardless of who can see the repo; a private repo can later be made
public or cloned; and git history is permanent. Tracking `source/` therefore
requires a **rights determination** — a PM029-class decision recording the
license obligations — **not a visibility change.**

Precedent for the tracked half: Product Mechanics 030 classifies the checked-in
Unicode 17.0.0 data as governed normative standards data rather than a code
dependency (`crates/terminal-core/unicode/`, with URLs, `SHA256SUMS` and the
applicable license retained beside it). The difference is the license: the
Unicode License v3 permits redistribution, and IPC/IEC licenses do not.

## Relationship to existing machinery — read before building anything new

Datum already has standards machinery. This folder is the layer that was
missing, not a replacement for any of it:

| existing artifact | what it owns | relationship to this folder |
|---|---|---|
| `docs/decisions/PRODUCT_MECHANICS_010_INDUSTRY_STANDARDS_COMPLIANCE.md` | **ratified**: `StandardsRegistry` / `StandardsRegistryEntry` as an **in-product mechanism** — resolved at runtime, standards-basis references attached to product objects | PM010's entries cite a standard; **this folder is where the cited document is actually held and its content extracted.** Complementary layers, not duplicates |
| `specs/STANDARDS_COMPLIANCE_SPEC.md` | precedence, per-standard support dispositions, cross-spec updates | the controlling contract. A disposition there should cite a section via a note here |
| `docs/STANDARDS_COMPLIANCE_INTEGRATION_GUIDANCE.md` | integration rationale across eight audit domains | names "a standards registry covering all eight audit domains" as a target |
| `research/standards-audit/STANDARDS_AUDIT.md`, `research/ipc-compliance/IPC_COMPLIANCE_RESEARCH.md` | 188 KB of standards research | **holds no standard text.** That is the gap this folder closes |
| `docs/decisions/PRODUCT_MECHANICS_035/064_*` | adopted drafting-standard authority as a Project object | distinct from document custody; PM035 explicitly separates "the standards registry that identifies their cited basis" from the drafting-standard object |

**The measured gap:** 188 KB of research across those two files, repeated IPC
citations throughout `docs/` and `specs/`, and **not one source document
retained** before this folder existed. That is why successive agents re-fetched
the same standards and returned designation-level summaries.

## Register

Status values: **ADOPTED** = ratified; requirements derive from it under a
recorded decision — *nothing here is ADOPTED yet*. **PROPOSED (DBV2 draft)** =
draft Library DBV2 requirements are mapped onto it, unratified, binding nothing.
**REFERENCE** = consulted, nothing derived. **UNVERIFIED** = sought and not
obtained; no claim may rest on it.

| designation | title / scope | revision held | status | source held | Datum note |
|---|---|---|---|---|---|
| IPC-2578 | Sectional Requirements for Product Data eXchange (PDX) — BOM, AML/ASL, ECR/ECO | **v1.0, November 2001** | **PROPOSED (DBV2 draft)** | `source/IPC-2578-v1.0-2001-11.txt` (88,859 B, full text) | `IPC_2578_BOM_AML.md` |
| IEC 61360 (series) | Standard data element types with associated classification scheme | via IDTA encoding, AAS Part 1 Metamodel 3.0.1 | **PROPOSED (DBV2 draft)** | `source/IDTA-01001-3-0-1-AAS-Part1-Metamodel.txt` (175,597 B) | `IEC_61360_DATA_SPEC.md` |
| IEC 61360-4 | Common Data Dictionary — PCB-mounted components | introduction only, 2 pages | **REFERENCE** | `source/IEC-61360-4-introduction-excerpt.txt` (3,920 B, excerpt) | class content NOT obtained |
| JEDEC JEP95 / MO-series | Registered package outlines | **none** | **UNVERIFIED** | none — all three PDFs failed with `SSLV3_ALERT_HANDSHAKE_FAILURE` | nothing claimed |
| IPC-7351 | Generic Requirements for Surface Mount Design and Land Pattern Standard | **none** (framework only, no source text) | **REFERENCE** | none — **knowledge extraction, not source** | `IPC_7351_LAND_PATTERNS.md`; factual framework (density levels, fillet-goal model, naming grammar) mapped onto the engine's IPC-7351B generators. See `docs/IPC_FOOTPRINT_SYSTEM.md` for implementation scope |
| IPC-7525 | Stencil Design Guidelines — solder-paste aperture (area ratio, aspect ratio, thermal windowpaning) | **none** (framework only, no source text); revision not pinned | **REFERENCE** | none — **knowledge extraction, not source** | `IPC_7525_STENCIL_DESIGN.md`; governs the paste aperture. Datum implements **nothing** from it yet — paste is a caller input; the note maps a gap |
| IPC-2221 | Generic Standard on Printed Board Design — **solder-mask provisions only** (clearance, SMD/NSMD, web/dam, via tenting) | **none** (framework only, no source text); revision not pinned | **REFERENCE** | none — **knowledge extraction, not source** | `IPC_2221_SOLDER_MASK.md`; mapped onto `PadstackMaskPolicy` / `mask_openings`. Other IPC-2221 domains would be sibling notes |
| IPC-SM-840 | Qualification and Performance of Permanent Solder Mask | **none** | **REFERENCE** | none — **acquisition NOT recommended** | cured-mask material/performance qualification (adhesion, class T/H). Fabricator material-datasheet territory, like IPC-SM-817; Datum's mask geometry does not consume it. Board acceptance lands in IPC-6012 |
| ANSI/EIA-649C | Configuration Management Standard (five CM functions) | **none** | **REFERENCE** | none | cited for CM function names only |
| ISO 10007 | Quality management — guidelines for configuration management | **none** | **REFERENCE** | none | cited for CM guidance only |
| IPC-2571 / 2581 / 2588 | PDX generic/package; design data; part list | **none** | **UNVERIFIED** | none | siblings of 2578, not obtained |
| IPC-1752A/B/C | Materials declaration management | **none** | **UNVERIFIED** | none | relevant to compliance data, not obtained |
| **Gerber X2 layer format** | The Gerber Layer Format Specification (Ucamco) — `.FileFunction` layer-function vocabulary | **revision 2021-11** | **PROPOSED (DBV2 draft)** | `source/Gerber-Layer-Format-Specification-rev-2021-11.txt` (314,044 B, full text) | `GERBER_X2_LAYER_FUNCTIONS.md` |
| IPC-SM-817 | General Requirements for Dielectric Surface Mounting Adhesives | **table of contents only** (Rev A 12/14) | **REFERENCE** | none — **acquisition NOT recommended** | `IPC_SM_817_ADHESIVES.md`; **IPC status: No Longer Maintained, no replacement named** |
| IPC-3406 | Guidelines for Electrically Conductive Surface Mount Adhesives | **none** | **REFERENCE** | none | status row only; **No Longer Maintained**. No Datum dependency |
| IPC-3408 | General Requirements for Anistropically Conductive Adhesive Films | **none** | **REFERENCE** | none | status row only; **No Longer Maintained**. No Datum dependency |

## Provenance and licensing cautions

1. **No license is held for any document in `source/`.** IPC-2578's text came
   from a third-party web posting, not from IPC. IPC and IEC sell these
   documents; that is their revenue model. Adoption with license obligations
   requires a numbered decision under Product Mechanics 029. **Not drafted, not
   assumed.** Until then, conformance notes in this folder record what the text
   says; they do not constitute a licensed adoption.
2. **IPC-2578 v1.0 is dated November 2001.** Later revisions may exist. Any
   conformance claim must name the revision it was tested against.
3. The IEC 61360 content here is a **secondary encoding** (IDTA's AAS metamodel
   re-specifies `DataSpecificationIec61360`), not IEC's own text. It is
   normative-grade for the data shape and is not a substitute for IEC 61360-1/-2.
4. **JEDEC and IPC-7351 are listed precisely because they are missing.** Package
   body dimensions for footprint generation have no confirmed authoritative
   source in this project. An agent that needs them must say so rather than
   inventing them or citing a designation it has not read.
5. **The Gerber specification's posture differs from every other row and is still
   UNRESOLVED.** Ucamco publishes it at no charge for implementation, and Datum
   already writes the format — unlike the IPC and IEC texts, which are sold. That
   is a materially different situation, but **its licence terms have not been
   read** and no redistribution right is claimed. The text sits in gitignored
   `source/` like the others. Whether it may be treated differently is a
   PM029-class owner decision, not an inference from "it was free to download."
6. **`IPC_7351_LAND_PATTERNS.md`, `IPC_7525_STENCIL_DESIGN.md` and
   `IPC_2221_SOLDER_MASK.md` are a new provenance class: KNOWLEDGE EXTRACTION,
   not source extraction.** No IPC-7351, IPC-7525 or IPC-2221 text is held. At
   owner instruction (2026-12-01) they record each standard's factual framework
   from established public knowledge, flagging every numeric value not checkable
   against a held source. The IPC-7351 and IPC-2221 notes map onto implemented
   engine code; the IPC-7525 note maps onto a **gap** (Datum implements none of
   it — paste is a caller input). All are REFERENCE only; none establishes
   adoption nor may be cited as a source-backed extraction. A requirement that
   needs an exact section, goal table, ratio threshold or clearance value
   triggers acquisition under a PM029-class rights determination.
7. **IPC-SM-817 acquisition is explicitly NOT recommended** — see
   `IPC_SM_817_ADHESIVES.md`. It is out of active revision, and its content is
   adhesive material qualification, which belongs to a supplier datasheet rather
   than to Datum. Recorded so the absence is a decision rather than a gap.

## Who consumes these notes

A standard is only properly adopted when something cites a SECTION of it. Current
consumers:

| consumer | cites | which requirement |
|---|---|---|
| Library Database DBV2 design (`.datum/scratch/dat-catalog-onboarding-requirements-9lr5/LIBRARY_DATABASE_DBV2_DESIGN.md`, §3K) | IPC-2578 §20 Characteristics; IEC 61360 `LevelType`, `ValueList` | **DBV2-R19** parametric value shapes |
| same, §3J/§3K | IPC-2578 §4.1 `globalLlifeCyclePhaseCode`; §9.1/10.1 `globalManufacturerPartStatusCode`, `globalPreferredStatusCode` | **DBV2-R20** lifecycle and preference enumerations |
| same | IEC 61360 AASc-009, AASc-010; IPC-2578 `#REQUIRED` attributes | **DBV2-R21** validation replaces peer approval |
| same | IPC-2578 §6.1 — two legal BOM encodings | **DBV2-R16** BOM is a projection |
| same | IPC-2578 §7.1 — refdes caution, as an ANALOGY only | **DBV2-R17** purchasing identity never inferred |
| same, §3Q/§3R | Gerber X2 `.FileFunction` value vocabulary (§5.6.3) | **DBV2-R29** inherited layer identity is remapped to a published vocabulary |
| same, §3U/§3V | Gerber X2 `Glue,(Top\|Bot)` — "glue spots" | **DBV2-R31** adhesive is a typed deposit, not a drawing layer |
| same, §3V | IPC-SM-817A §3.2–§3.5 — the ABSENCE of any geometric requirement | **DBV2-R32** a deposit record carries geometry only; material properties are a process basis |
| same, §3T | IPC revision-table status rows for IPC-SM-817 / 3406 / 3408 | **DBV2-R30** adhesive-bearing assets are flagged as the legacy class |
| `specs/LAYER_IDENTITY_REMAP_SPEC.md` (DRAFT, untracked) | Gerber X2 `.FileFunction` vocabulary | the remap target; phases 2–6 |

That design document is **DRAFT and unratified**, which is why every row above is
PROPOSED (DBV2 draft) rather than ADOPTED. Note that it currently lives in a
gitignored scratch directory; a consumer in an untracked location is a weak link
and should be promoted when the owner decides its placement.

## Standards-basis links — grounding a prototype (or surface) in a note

For document control, a GUI prototype or other surface that is **grounded in**
an interpreted standard declares it in **both** directions, so neither side
drifts silently:

1. **In the prototype** (`docs/gui/prototypes/<name>.html`):
   - a machine-readable attribute on one element —
     `data-standards-basis="docs/standards/<NOTE>.md[;docs/standards/<NOTE2>.md]"`
     (repo-relative note paths; the crawlable seam for document-control tooling);
   - a visible line, e.g.
     `Standards basis: IPC-7351 land patterns (Datum interpretation · REFERENCE)
     — grounded in, not a compliance claim`.
2. **In the note** (`docs/standards/<NOTE>.md`): a row in its consumers table
   naming the prototype.

**What the link asserts.** That the surface is grounded in Datum's
interpretation of the standard, carrying the note's **status**
(REFERENCE/extract-only today). It becomes a **compliance** statement only when
the note is ADOPTED against a held source cited by section — not before, or it
overclaims.

**Cost.** Adding or changing a `data-standards-basis` link is a prototype edit:
it runs under the visual-truth lane marker and reconciles the prototype's ETM
consumers in the same change, per the GUI prototype rules. This is the
lightweight tier; an ETM-registered or numbered-decision mechanism is a separate
owner-ratified step this convention is designed to grow into.

## Adding a standard to this folder

**Provenance first — fix the class before writing.**
- **Source-backed** — the text is held: put it in `source/` named
  `<DESIGNATION>-<revision>-<date>` and append its SHA-256 to `source/SHA256SUMS`.
- **Extract-only** — no text held: `source/` stays empty for it. The note is
  knowledge extraction (caution 6) and its status is at most REFERENCE.

Then:
1. Add a register row with an honest status and the provenance class.
2. Write the Datum conformance note to the house rules below.
3. If a requirement derives from it, that requirement cites the **section** (a
   source-backed note) or the named implementation constant (an extract-only
   note). A designation alone shapes no data.

**House rules for the note body:**
- **One note, one standard.** The note describes only its own standard, stated
  positively — what that standard defines. A concern another standard owns is
  simply absent. This is a hard rule: no "out of scope" section, and no pointer
  to where another standard's specs live, even a positive one.
- **Anchor to the engine.** Map the standard onto the real code — exact field
  spellings, enumeration literals, `path.rs:line` citations — and record each
  Datum difference as a deliberate deviation.
- **Flag what you cannot verify.** Mark every numeric value not checkable
  against a held source. An extract-only note flags its entire numeric content
  this way; a source-backed note flags only the gaps.
