# Place Component library audit

Owner QA, November 20, 2026. The Place Component screenshot shows 196 results for `npn`, gray footprint outlines, a mask/paste warning, and a component-value validation error. The visible portion does not identify the selected footprint revision or highlight an unambiguous transistor. SOT-23 is a representative match for the pictured three-pad layout and triangular marker. The pinout alone cannot establish the selected symbol.

## What the installed library contains

The audit opened the personal workspace database at `~/.local/share/datum-eda/library/library.sqlite` read-only. At schema version 2, generation 2, its current revisions comprise 17,527 Symbols, 17,527 Units, 3,142 Footprints, 3,142 Packages and 56,220 Padstacks. It contains zero native Part, Entity or PinPadMap heads. A designer can find a named electrical symbol in this catalog without there being a ready-to-place physical assembly for it. Projects may have their own configured parts.

Every current head resolves to its stored payload. Every dependency declared by a current head resolves to its target revision. For all 3,142 footprints the recorded source SHA-256 matches both the retained source bytes in SQL and the installed KiCad file. These checks establish storage and reference integrity for the checks performed. They do not certify every converted drawing, electrical pin or manufacturing output.

## Where the visible discrepancies first arise

| Symptom | Source and storage evidence | First discrepancy and impact |
| --- | --- | --- |
| Outer contour and silkscreen look alike | The matching SOT-23 source contains an `F.CrtYd` placement courtyard. The stored footprint retains a 16-vertex courtyard and distinct mechanical, fabrication and silkscreen drawing lists. This outline has no copper keepout semantics. | The preview collects drawable paths from all three roles without their layer identity, then paints a single muted color. All 3,142 current footprints contain drawable graphics in at least two roles. |
| Pin-one triangle appears hollow | SOT-23 declares a filled silkscreen polygon. Its stored polygon retains the filled-shape representation. Twenty current footprints have one such filled silkscreen polygon each. | The preview emits the closed perimeter and strokes it. It never paints the interior. Gerber has its own previously tracked output issue. |
| “Mask/paste unresolved” and “Resolved source unavailable” | All 56,220 padstacks inherit the mask setting. For paste, 55,652 inherit and 568 explicitly suppress it. All 3,142 footprints have an inherited-policy pad and lack a process-basis selector. No explicit numeric mask/paste margin or ratio form was found in their retained sources. SOT-23 pads 1–3 explicitly declare F.Cu, F.Mask and F.Paste without an explicit margin. | The placement summary creates a temporary library browser without the model its inspection routine requires. It returns “Resolved source unavailable” before examining pad policy. It also defaults to the first pad in UUID order, regardless of the mapping-pad selection. The accurate result with the stored data can be “inherits, awaiting process settings.” Effective aperture dimensions require an applicable process basis. |
| “Enter the component value before Apply or Place” | All 17,527 stored Symbols have a nonblank Value field. All 196 NPN matches have a stored value equal to their symbol name. The source and SQL both give 2N3904 the value `2N3904`. Generic `Q_NPN_BCE` also has a symbol value, which a designer may wish to replace. | The picker initializes the editable draft only from a native Part. The SQL Symbol preview has no native Part and starts blank. The engine correctly rejects that blank draft. A source value can seed the editable field without establishing an MPN, package or pin map. |

Code paths inspected in the working tree based on `9709c312` include concurrent picker work. The database counts and source comparisons are independent of the GUI build. The exact executable that produced the screenshot was not identified.

- [Preview geometry projection](../../crates/gui-protocol/src/library_footprint_acquisition.rs) and [outline rendering](../../crates/gui-render/src/library_footprint_outlines.rs)
- [Placement process summary](../../crates/gui-render/src/library_footprint_preview.rs), [inspection context](../../crates/gui-protocol/src/library_browser.rs), [source pad conversion](../../crates/engine/src/import/kicad_footprint_library/pads.rs) and [effective process resolution](../../crates/engine/src/pool/process.rs)
- [Editable draft initialization](../../crates/gui-app/src/editor/runtime_component_picker.rs), [SQL preview construction](../../crates/gui-protocol/src/library_sql_acquisition.rs) and [engine validation](../../crates/engine/src/api/native_write/library_component_configuration.rs)

## Where footprints really are missing

The original migration staged 3,122 of 15,416 footprint entries and refused 12,294. A later repair admitted 20 SOT-23-family footprints while retaining the historical refusal rows. It originally staged 17,527 symbol entries and refused 5,056. The active catalog and the historical migration inventory answer different questions.

The comparison below reads each current symbol's descriptive Footprint field and looks for an exact match to an active footprint's source library and name. Each symbol counts once. A match establishes catalog availability only. Pin mapping and package suitability require separate evidence.

| Symbol population | Named footprint available | Named footprint absent | No named footprint |
| --- | ---: | ---: | ---: |
| All 17,527 current symbols | 1,912 | 12,146 | 3,469 |
| 196 matching the NPN query | 16 | 99 | 81 |

Of the 12,146 absent references across the full symbol catalog, 12,113 point to 1,775 distinct source footprints with recorded refusals. The remaining 33 point to 19 distinct source keys for which this inventory contains no exact row. The reason those 19 keys are absent remains unverified.

The 99 NPN references correspond to **22 distinct footprints**, all with explicit import refusals. Their first recorded refusal reasons account for 14 footprints with unsupported `remove_unused_layers`, six with unsupported `fp_poly`, one with unsupported `zone_connect`, and one with sub-nanometre source length. A first refusal does not enumerate all unsupported features.

For example, 2N3904 names `Package_TO_SOT_THT:TO-92_Inline` and 2N2219 names `Package_TO_SOT_THT:TO-39-3`. Both references survive in SQL. Both physical footprints were refused for `remove_unused_layers` on the first pad. Twenty-three NPN symbol rows point to TO-92_Inline alone. All 16 NPN matches with an available named footprint point to SOT-23. Having three pads is insufficient evidence for substituting it for a through-hole package.

## Tracking

The preview layer and fill issue is `dat-preview-footprint-layers-nuqh`. The misplaced process warning and pad context are `dat-picker-process-context-v532`. The editable symbol value is `dat-picker-symbol-value-s9ak`. Converter coverage continues under `dat-remaining-footprint-coverage-qqq9`. This audit changed no library records or product code.
