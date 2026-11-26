# IPC-2578 — BOM, AML/ASL and characteristics

**Standard:** IPC-2578, *Sectional Requirements for Product Data eXchange (PDX)*
**Revision read:** v1.0, November 2001
**Status: PROPOSED (DBV2 draft)** — draft requirements DBV2-R19/R20/R21 map onto this
standard, but those requirements are an unratified draft and the PM029 license
decision is undrafted. Nothing here is a ratified adoption or a conformance
claim.
**Source text:** `source/IPC-2578-v1.0-2001-11.txt` (88,859 B, full text)
**License:** none held — see `README.md` §Provenance before claiming conformance.

**Consumed by:** Library Database DBV2 design §3K (DBV2-R16/R17/R19/R20/R21) — see
`README.md` §Who consumes these notes. That design is DRAFT and unratified.

This is a Datum conformance note, not the standard. It records exact field
spellings, exact enumeration literals and Datum's deviations. Section numbers in
headings are the standard's own. Cite sections from here; never cite "IPC-2578"
alone.

IPC-2578 is an **interchange format** — a DTD describing a document that crosses
between systems. It constrains Datum's logical model and its export shape. It has
**no authority over physical storage layout** (table design, indexing); that is a
Datum-side decision driven by query, integrity and migration requirements.

## Element tree

`Items`/`Item` (4, 4.1) · `SerialNumbers` (5) ·
`BillOfMaterial`/`BillOfMaterialItem` (6, 6.1) ·
`ReferenceDesignators`/`ReferenceDesignator` (7, 7.1) ·
`AlternateItems`/`AlternateItem` (8, 8.1) ·
`ApprovedManufacturerList`/`ApprovedManufacturerListItem` (9, 9.1) ·
`ApprovedSupplierList`/`ApprovedSupplierListItem` (10, 10.1) ·
`ChangeHistory` (11) · `Changes`/`Change` (12) · `Approvers` (13) ·
`AffectedItems` (14) · three `*Markups` families (15–17) ·
`ManufacturerParts`/`ManufacturerPart` (18, 18.1) ·
`SupplierParts`/`SupplierPart` (19, 19.1) · `Characteristics` (20)

## 4.1 Item — the part master

`itemIdentifier` (#REQUIRED), `itemUniqueIdentifier` (ID, #REQUIRED),
`globalLlifeCyclePhaseCode`, `globalProductTypeCode`, `ItemClassification`,
`revisionIdentifier`, `versionIdentifier`, `proprietaryProductFamily`,
`category`, `globalProductUnitOfMeasureCode`, `makeBuy`,
`minimumShippableRevision`, `revisionReleasedDate`, `revisionIncorporatedDate`,
`isSerializationRequired`, `isCertificationRequired`, `ownerName`,
`ownerContactUniqueIdentifier`, `IsTopLevel` (#REQUIRED), `description`.

- `globalLlifeCyclePhaseCode` ::= Design | Preliminary | Prototype | Pilot |
  Conditional | Production | Pending | Inactive | Unqualified | Disqualified |
  Obsolete | Other
- `makeBuy` ::= Make | Buy | Consigned | VendorManaged | Subcontracted |
  Unspecified | Other

**The standard's own defects, which a conforming implementation must match
exactly:** `globalLlifeCyclePhaseCode` carries a **doubled L**. One `makeBuyOther`
row gives its type as `CDATE` rather than `CDATA`. Casing is inconsistent across
tables (`ItemClassification`, `GlobalProductTypeCode`,
`ProprietarySequenceIdentifier`, `IsTopLevel` capitalised; most others not).

## 6.1 BillOfMaterialItem

`revisionIdentifier`, `isSerializationRequired`,
`globalBillOfMaterialTypeCode`, `notes`, `BillOfMaterialItemIdentifier`,
`billOfMaterialItemUniqueIdentifier` (IDREF), `itemQuantity`,
`globalProductQuantityTypeCode`, `description`,
`ProprietarySequenceIdentifier` — the last is defined as **"Find number"**.

- `globalBillOfMaterialTypeCode` ::= DirectMaterial | IndirectMaterial |
  Subassembly | PhantomSubassembly | EndProduct | Kit | Setup | AsNeeded |
  Reference | Nontangible | Other
- `globalProductQuantityTypeCode` ::= PerAssembly | PerSetup | AsNeeded |
  Shrinkage | Other

**Two legal BOM encodings, stated normatively in §6:** either "collects all
identical part numbers and indicates the quantity and reference designator(s)",
or "separately lists each reference designator and the associated part number". A
conforming consumer may have to convert between them. **Both are legal; a Datum
BOM projection must be able to produce either.**

## 7.1 ReferenceDesignator

One attribute: `referenceDesignatorName` (#REQUIRED). With a normative caution:

> "Although there is sometimes correlation between the item type and the reference
> designator letter (R1 is a resistor, C2 is a capacitor, etc), the reference
> designator letter cannot be relied on to define item type. **Intelligent
> interpretation of reference designators is not recommended.**"

Scope note: this forbids inferring **item type** from a refdes letter. It is an
**analogy** for Datum's rule against inferring **purchasing identity** from a
symbol name — same discipline family (a label is not a fact about the part),
different field. It does not independently state Datum's rule.

## 9.1 / 10.1 AML and ASL — the standard form of approved alternates

`Item` → `ApprovedManufacturerListItem` → `ManufacturerPart`, and the supplier
equivalent. This is how "approved alternates on a BOM line" is expressed in the
industry, and it maps onto a function-level entity with specific orderable parts
beneath it.

- `globalManufacturerPartStatusCode` ::= Approved | QualityHold |
  UnderQualification | Unqualified | Disqualified | Obsolete | Nonpreferred |
  Conditional | Reference | Other
- `globalPreferredStatusCode` — preference ranking, **1 = first choice**

**"Obsolete" is an enumeration value in a standard, not a Datum concept.**

## 20 Characteristics — four typed value shapes

Not an attribute-value bag. Four distinct elements:

| element | attributes (exact spellings) |
|---|---|
| `MeasuredCharacteristic` (20.1) | `measuredCharacteristicName`, `measuredCharacteristicValue`, `engineeringUnitOfMeasure`, `engineeringNegativeTolerance`, `engineeringPositiveTolerance`, `definitionSource` |
| `RangedCharacteristic` (20.2) | `rangedCharacteristicName`, `rangedCharacteristicLowerValue`, `rangedCharacteristicUpperValue`, `engineeringUnitOfMeasure`, `engineeringNegativeTolerance`, `engineeringPositiveTolerance`, `definitionSource` |
| `EnumeratedCharacteristic` (20.3) | `enumeratedCharacteristicName`, `enumeratedCharacteristicValue`, `definitionSource` |
| `TextualCharacteristic` (20.4) | `textualCharacteristicName`, `textualCharacteristicValue`, `definitionSource` |

- `engineeringUnitOfMeasure` allowed values, as listed: **OHM, FARAD, HENRY,
  VOLT, AMP, WATT, HERTZ, JOULE, LUMEN**. No length, temperature, time or mass —
  **a mechanical dimension has no legal unit in this list. This is a real gap.**
- Tolerances are **positive floating-point percentages in both directions**
  ("-15% is expressed as 15.0").
- `definitionSource` is **a URL to the list of allowed values**, with the
  standard's own examples pointing at `http://webstds.ipc.org/...`. This is the
  hook where an external dictionary (IEC 61360) plugs in — see
  `IEC_61360_DATA_SPEC.md`.

## Datum deviations, recorded as deliberate

1. **`engineeringUnitOfMeasure` must be widened.** The nine listed units cannot
   express a mechanical dimension, a temperature, a time or a mass.
2. **`levelType` (min/nom/typ/max)** — **ATTRIBUTION NARROWED 2026-11-25.** Taken
   from **IDTA's `DataSpecificationIec61360`, a secondary re-specification**, NOT
   read from IEC 61360-1/-2 itself. Adopted because `RangedCharacteristic` offers
   only lower/upper and cannot express a nominal or typical value. See
   `IEC_61360_DATA_SPEC.md`, which holds the limit: only a **2-page introduction
   excerpt** of IEC 61360-4 is held, no licence, and **constraint identifiers
   prefixed `AASc-` are IDTA's, not IEC's.**
3. **Value identity:** a resolvable identifier is preferred over a bare string for
   enumerated values, per the `ValueReferencePair` shape **as IDTA re-specifies it**,
   same provenance limit as item 2.

> **Why this was narrowed.** The flat phrasing *"taken from IEC 61360"* read as a
> derivation from the standard. The limit was correctly recorded in
> `IEC_61360_DATA_SPEC.md` and **not swept for in this note**, so the DBV2 spec's
> §4.5 inherited the unqualified version and over-attributed `LevelType` and the
> AASc constraints to IEC. Found by `visual-refinement` sweeping for the
> IPC-SM-817A over-attribution class. **Second instance of the same shape in these
> notes: the caveat lives in one file and the unqualified claim in another.**
> IPC-2578 and the Gerber Layer Format Specification are full texts held and carry
> no such caveat.

Where Datum must add an enumeration value, it uses the standard's own
`*Other` + `*OtherCode` escape rather than extending the enumeration.

## What conformance to this standard does NOT establish

These field and enumeration checks test a record's **shape**: that a required
attribute is present, that a value is a legal literal, that a measured value
carries a unit. They say **nothing about whether the record is true.** A record
can be fully conformant and name a manufacturer part that does not exist.
**Standards conformance is not a corroboration mechanism.** Purchasing identity
must be authored or corroborated against a source that knows the part.
