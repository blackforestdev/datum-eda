# IEC 61360 — property definition template

**Standard:** IEC 61360 series, *Standard data element types with associated
classification scheme*
**Revision read:** via IDTA encoding — AAS Part 1 Metamodel 3.0.1, which
re-specifies `DataSpecificationIec61360`
**Status: PROPOSED (DBV2 draft)** — draft requirements DBV2-R19/R20/R21 map onto this
standard, but those requirements are an unratified draft and the PM029 license
decision is undrafted. Nothing here is a ratified adoption or a conformance
claim.
**Source text:** `source/IDTA-01001-3-0-1-AAS-Part1-Metamodel.txt` (175,597 B)
**Also held:** `source/IEC-61360-4-introduction-excerpt.txt` (3,920 B, 2 pages,
REFERENCE only)
**License:** none held for IEC's own text — see `README.md` §Provenance.

**Consumed by:** Library Database DBV2 design §3K (DBV2-R16/R17/R19/R20/R21) — see
`README.md` §Who consumes these notes. That design is DRAFT and unratified.

This is a Datum conformance note, not the standard. **Important provenance
caveat:** the content below is a **secondary encoding**. IDTA's metamodel
re-specifies the IEC 61360 data specification; it is normative-grade for the data
shape, but it is not IEC 61360-1/-2 itself. Constraint identifiers prefixed
`AASc-` are IDTA's, not IEC's.

IEC 61360 supplies what IPC-2578's `definitionSource` URL points *at*: the
authority that defines a property, its unit and its permitted values. The two
standards compose — IPC-2578 gives the value shape, IEC 61360 gives the property
definition.

## DataSpecificationIec61360 — attributes and cardinality

| attribute | type | cardinality |
|---|---|---|
| `preferredName` | multi-language string | **mandatory** |
| `shortName` | multi-language string | 0..1 |
| `unit` | string | 0..1 |
| `unitId` | Reference | 0..1 |
| `sourceOfDefinition` | string | 0..1 |
| `symbol` | string | 0..1 |
| `dataType` | DataTypeIec61360 | 0..1 |
| `definition` | multi-language string | 0..1 |
| `valueFormat` | string | 0..1 |
| `valueList` | ValueList | 0..1 |
| `value` | string | 0..1 |
| `levelType` | LevelType | 0..1 |

Only `preferredName` is mandatory. Everything else is optional, which means a
conforming record can be nearly empty — conformance is a floor, not a quality bar.

## DataTypeIec61360 — 19 literals

DATE · STRING · STRING_TRANSLATABLE · INTEGER_MEASURE · INTEGER_COUNT ·
INTEGER_CURRENCY · REAL_MEASURE · REAL_COUNT · REAL_CURRENCY · BOOLEAN · IRI ·
IRDI · RATIONAL · RATIONAL_MEASURE · TIME · TIMESTAMP · HTML · BLOB · FILE

Note the deliberate separation of **measure** (a physical quantity, needs a unit),
**count** (dimensionless) and **currency**. That distinction is what makes the
unit constraint below checkable.

## LevelType — four independent booleans

`min` · `max` · `nom` · `typ`

This is how a datasheet parameter with min/nom/typ/max columns is modelled, and it
is **why Datum takes `levelType` from IEC 61360**: IPC-2578's
`RangedCharacteristic` offers only lower/upper and cannot express a nominal or a
typical value. A datasheet that gives V_OL typ = 0.4 V, max = 0.5 V is not
expressible in IPC-2578 alone.

## ValueList — enumerations resolve, they do not float

`ValueList` = 1..\* `ValueReferencePair { value, valueId: Reference }`

An enumeration entry is **a value plus a resolvable identifier**, not a bare
string. This is what makes "X7R" mean the same thing across two libraries.

## Machine-checkable constraints — adopted as written

- **AASc-009** — if `dataType` is one of INTEGER_MEASURE, REAL_MEASURE,
  RATIONAL_MEASURE, INTEGER_CURRENCY, REAL_CURRENCY, then `unit` **or** `unitId`
  **shall** be defined.
  → *A measured value without a unit is a detectable defect, not a matter of
  opinion.*
- **AASc-010** — `value` and `valueList` are **mutually exclusive**.

These two, plus IPC-2578's `#REQUIRED` attributes, are the mechanical substitute
for peer voting on library correctness: a record is checked, not balloted.

**Scope limit, same as the IPC note:** these constraints test **shape**, never
truth. A record satisfying AASc-009 and AASc-010 can still be wrong about the
part. Conformance is not corroboration.

## Identity — IRDI

IEC 61360 requires a **globally unique identifier per concept**: an **IRDI**,
conforming to the ISO/IEC 11179 series (registration per ISO/TS 29002-5). A
property is not identified by its name; it is identified by its IRDI, and the name
is a label on it.

## IEC 61360-4 (Common Data Dictionary, PCB-mounted components) — REFERENCE ONLY

**Only the 2-page introduction was obtained. Class names, class codes and class
counts are NOT held and nothing may be claimed about them.**

What the introduction does state, quoted:

> "Within the classification hierarchy, sub-classes inherit properties from those
> classes above them in the tree"

plus: the dictionary is "a hierarchical classification of components in a
classification tree", with "a set of characteristic properties (DETs) associated
with each class", and "where relevant, conditions for which the property values
are valid".

**Why this matters to Datum:** property inheritance down a classification tree is
exactly the mechanism that avoids redeclaring "capacitance" for every capacitor
subclass. It is the standards-world equivalent of per-category property sets. The
inheritance *rule* is confirmed; the actual class tree is not held.

Selective downloads from the IEC CDD are offered as HTML openable as
spreadsheets — a route to the class content if acquisition is authorised.
