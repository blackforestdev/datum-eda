# Core library local rollout

Task: `dat-library-core-live-rollout-cc3c`. The owner accepted the proposed
normal-location rollout and small real-design check with “I agree please proceed.”
This operational delivery uses the completed b3av implementation at
`a20281b638ea1f8d23ddbaf97fae76fc4ddf86f0`; it changes no product source or
conditional-feature selection.

The normal library directory and cached resource policy were previously absent.
Existing configuration and data were copied to a verified private backup before
publication. Datum's measured, create-only policy installer installed finite
host limits. The engine's verified SQLite backup service published the immutable
operational catalog to
`/home/bfadmin/.local/share/datum-eda/library/library.sqlite`: schema 2,
generation 1, 97,405 active assets and roots. The original migration store remains
byte-identical to its accepted baseline. The separately managed QA catalog was
not merged into it.

A fresh application session in an isolated owned desktop opened the default
catalog, searched `R_0805`, and inspected the selected
`R_0805_2012Metric_Pad1.20x1.40mm_HandSolder` footprint, generation 1,
asset `2504928e-cd32-5d5a-a265-ac3e7ecd21f7`. Its inspector showed the normal
library path and revision. This establishes default-path discovery, search and
selection; it does not claim that inspecting a catalog entry newly acquired or
adopted it into the design.

The existing human-authored `QA_TEST111501` single-resistor native project was
copied without operational credentials. Its schematic and retained component
were reused. Ordinary journaled commands added two terminal copper extensions
and a rectangular outline. The normal release check persisted zero errors,
warnings and waivers at revision
`c540cedc9c19a0edc3bd17925e3ec7c4126d1f5983cfc58f36ab3d9bc449454c`.
The standard gated output command generated three successful artifact records:
BOM, placement and drill, comprising four files. The SMD-only design has no
drill hits. Outputs retain their actual `manual_debug_export` / `not_validated`
status; this is bounded ordinary-use proof, not fabrication or full CAM
qualification.

Evidence is retained locally in `.datum/scratch/library-core-live-rollout/`:
`backup-manifest.json`, `bootstrap.json`, `publish.json`,
`single-resistor-source.json`, `single-release.json`, `single-output.json`,
`gui/selected-final.png`, `gui/result.json`, `input/transport.json`, and
`final-verification.json`. The manifest and final verification confirm unchanged
prior configuration entries and both original project sources. The isolated
GUI, companions and input owners stopped, with private runtime removal verified.
Existing matching release binaries were reused under the compiler lock without
moving or replacing them. No input or signal was sent to the owner's session;
its lifetime is not asserted.

The attempted two-resistor copy remains separate evidence: its schematic net
merge needs a PCB correspondence update outside the current supported revision
family. It was not represented as passing. Incidental follow-ups are
`dat-pcb-net-merge-rollout-7ly0`, `dat-forward-audit-dispatch-p7hq` and
`dat-native-rules-query-source-eg12`; none selects or authorizes successor work.
Accepted b3av proof, original projects, prior configuration and deferred Project
SQL/V3 and simultaneous-revision boundaries remain preserved.

Independent review: consolidated bounded operational rollout PASS from the
independent review lane, session `01a1ed2c-59e6-7383-9a04-c6e710634357`.
Review covered the recorded owner grant, unchanged source/configuration,
publication and profile reports, actual final GUI selection, journaled design
changes, check basis, artifact bytes and owned teardown. The reviewer confirmed
the retained limits above and reported clear-safe.
