# Resistor placement from the normal library

Owner-reported defect: Place Component in a new schematic returned no results
for `resistor`. Task: `dat-sql-picker-resistor-742i`.

The delivery exit criterion is the actual designer workflow: a new empty native
Project must find and preview the resistor, configure its value and footprint,
confirm the pin correspondence, place it, Save, and cold-reopen the saved
component. Build or library browsing alone does not satisfy this criterion.
Independent final review and normal landing gates remain required.

## Repair

The bundled catalog retained the description `Resistor` outside the Symbol's
engineering payload, whose name is `R`. Migration omitted that description from
SQL discovery. An explicit trusted, generation-checked maintenance request now
repairs the disposable search projection using exact retained source identity,
fingerprint and name. Migration cutover and later projection writes retain this
metadata. Existing nonempty authored descriptions take precedence; payloads, revisions,
generation and history are unchanged by this repair. Normal searches remain SQL
reads; there is no implicit startup repair or resource-policy increase.

The picker now consumes the engine's `unavailable` status without discarding
supported matches. Supported exact names and descriptions rank before pagination.
Real product tests also exposed and corrected the nested footprint handoff,
review suspension/restoration, configuration-control focus, and scroll ownership
of the picker above an underlying Library pane. These use the existing authoring,
review, acquisition and shared viewport mechanisms.

## Evidence

Machine-local evidence is retained under `.datum/scratch/sql-picker-resistor/`.
`final-verification.json` identifies source/binary hashes, the new Project and
the inspected captures. Release build 3 passed for GUI, CLI and daemon; subsequent
GUI-only builds 4 and 5 passed with unchanged common engine/protocol sources and
the same CLI/daemon. The guarded engine maintenance integration test passed;
four guarded protocol SQL acquisition tests passed. Source-health checks passed.

Independent final review returned a bounded PASS for this candidate and the
observed placement/persistence workflow. `final-review.json` retains the reviewed
source pins, evidence hashes, scope and reviewer session. Normal landing gates
remain separate from that review.

The final candidate used a standard CLI-created Project with five initial
canonical files and the normal live catalog. Ordinary isolated Wayland/Vulkan
GUI input found `R — Resistor` on the first page, reviewed/adopted exact library
revisions, configured `10k` and `R_0805_2012Metric`, confirmed pad 1 to pin 1 and
pad 2 to pin 2, and placed `R1`. Save and cold reopen retained the component;
the inspector showed one binding and zero unavailable bindings. Public resolver
queries independently returned one authored component and its placed symbol at
revision `0cd19cc33165927abd64ebd1ef295e8da3ada6ad7b18c9cff0b6a09ace47966b`.
Persisted Part and pin-map records agree with the visible configuration.

Supplemental controls retained earlier raw attempts: cancel before acquisition
left all five initial canonical files unchanged; canceling a footprint adoption
review restored `10k` with no chosen footprint. Failed attempts were preserved
and prompted fixes; they are not passing placement evidence. All owned GUI,
daemon, compositor and private input/bus processes were stopped and their runtime
cleanup recorded. The owner's `QA_TEST_02` was not used or edited.

This is one component-placement repair, not whole-library or manufacturing
qualification. The CLI `project validate` check failed solely because it rejects
schema 2 as unsupported; its raw result is retained in `saved-validation-5.json`
and follow-up `dat-schema2-project-validation-chlc` remains unselected intake.
No validator PASS is claimed. Existing accepted migration and rollout evidence
retains its original scope.
