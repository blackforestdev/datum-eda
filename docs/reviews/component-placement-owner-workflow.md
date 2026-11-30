# Component selection and placement — owner discussion, 2026-11-29

The owner wants to reconsider the whole path from finding a device to placing and later editing it. Selection feels slow and requires too many accepts. The resistor example exposed both interaction overhead and uncertainty about which library Datum was changing.

## What prompted the discussion

- **First resistor.** Selecting R_US and an 0805 footprint led through project-format and library-revision reviews before placement. Moving format setup to Open and preparing previews automatically reduced eight intermediate library actions to three. Two Apply actions and a Continue remained. On the PCB, the working linked-part route required schematic transfer, then a Move from the staging position. [Placement audit](../../.datum/scratch/dat-m0jv/placement-audit.md)
- **Second resistor.** R2 already showed pads 1 and 2 assigned. Inspection of the saved project found that R1’s configuration had created a project-local Part and pin map. R2 reused them. The shared database retained its original hash. The owner welcomed the faster second selection and was relieved the global library was untouched, but remains undecided about automatically saving reusable local definitions.

## How the owner designs

The owner builds analog circuits a section at a time: a differential input for the first gain stage, then a current mirror in a cascode topology. Often the resistor or capacitor belongs at a known node before its value is known. Sometimes the owner would leave it open; sometimes they use 1 kΩ or 10 kΩ temporarily, then propagate calculated or simulation-sweep values back into the schematic. A reference design can supply all the starting values and still need tuning. On the same sheet, a semiconductor or embedded controller may already have an exact part number, a device-specific symbol, and a known package and pinout.

For rework, the owner prefers double-click or right-click **Properties** on the device in context. Datum already has those entry points. **Agreed behavior:** changing R7 from 10 kΩ to 8.2 kΩ changes only R7’s value. R8 keeps its value; both footprints, wiring, pin maps and shared definitions stay intact. Save/reopen and Undo should preserve that scope.

## Library ideas still under discussion

- The owner suggested selecting a resistor symbol, then a familiar physical option such as 0402, 0603, 0805 or a through-hole ¼ W resistor, with a verified pin map ready on first use. DBV2 already describes package, footprint and map references together. The tested catalog had symbols and footprints but zero Parts or pin maps. Imported KiCad R_US supplied an empty default footprint and an R_* search filter. [Physical-choice definition](../../specs/SHARED_LIBRARY_ASSET_SPEC.md#L966)
- EAGLE’s device/package variants, Altium’s database rows referencing reusable drawings, and Cadence’s database-part selection offered different ways to express the relationship. The owner sees value in Altium’s flexibility and a practical limit: a DIY designer is unlikely to build a company-style parts database before drawing a circuit.
- The existing [placement contract](../contracts/SCHEMATIC_AUTHORING_TOOL_CONTRACT.md#L521) requires value, footprint and mapping before normal canvas placement. How ordinary capture could also support topology-first drawing is open. Other open questions include when to choose a footprint, how to handle a tuned value during later Part assignment, which associations ship with Datum, and when a local choice becomes reusable. Repeat placement, provisional-value flags, generic versus orderable parts, and schema changes were discussion ideas. The owner has reserved those decisions.
