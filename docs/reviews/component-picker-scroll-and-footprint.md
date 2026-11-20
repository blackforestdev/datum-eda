# Continuous search and selection-time footprint choice

Task `dat-picker-scroll-footprint-62sg` addresses the owner's fresh-build QA:
Previous/Next library pages had returned, and a selected resistor did not expose
footprint configuration until after adoption. The existing L-H H1/H2/H5 target
and Schematic Authoring contract already require continuous results and combined
electrical/value/physical selection. Those authorities are unchanged. Earlier
`dat-sql-picker-resistor-742i` evidence retains its original bounded scope.

SQL metadata batches now extend one scrollable result list near its end. Loaded
rows retain their order, selection and preview; Search and the footer stay fixed.
Failed continuation stops with a refusal instead of automatically retrying.
Selected, qualified SQL Symbol previews expose Value and Footprint immediately.
Explicit revision reviews still precede project adoption and canonical component
writes. Draft value, footprint and mapping survive both review and Cancel.
The reported Rust warnings were removed through unused-code cleanup and test-only
helper scoping, without suppressing warnings or changing dependency authority.

## Verification

Machine-local proof is retained in `.datum/scratch/picker-scroll-footprint/`:
`build-result.json`, `product-verification.json`, `persisted-choices.json`, raw
build/test logs, and the named GUI captures. The matching release GUI/CLI/daemon
build and final incremental GUI build passed with zero Rust compiler warnings.
The build guard's separate cache soft-target notice is not a compiler warning;
the resource policy and limits were not increased.

A standard CLI-created Project began with five canonical files. Ordinary isolated
GUI input showed continuous 32 → 64 → 96 results without paging controls and
immediate configuration for both `R` and `R_US` before Symbol adoption. Canceling
the initial pending form left all five files unchanged. The `R_US` draft retained
`10k`, `R_0805_2012Metric`, and explicit pad 1/pin 1 and pad 2/pin 2 correspondence
across footprint and Symbol reviews, including Symbol-review Cancel.

After the recorded controller interruption below, the same Project was resumed
and the unsaved draft reconfigured through ordinary UI. `R1` was placed using
`R_US`, `10k`, and `0805`. A second complete selection used `R`, `4k7`, and
`R_0603_1608Metric`; after adoption, loading another result batch retained its
value, footprint and confirmed mapping. It was placed as `R2`. Save and cold
reopen retained both components. Public resolver queries and persisted Part/map
records agree with the visible choices; saved JSON hashes were unchanged across
cold reopen. The final inspector reported 31 matching source materializations.

Five focused SQL acquisition regressions and one Project-source authority test
passed. Independent final review returned a bounded PASS for this candidate and
the recorded workflow; `final-review.json` retains its scope and reviewed hashes.
Source-health and the unchanged evidence-route baseline checks
passed. All owned GUI, daemon, compositor, input and private bus processes were
stopped, with runtime cleanup recorded. The owner's `QA_TEST_02` was not used.

## Retained limits and failed attempts

The first GL compositor capture attempt produced partial/black frames and failed;
it supplies no visual acceptance. The existing owned pixman compositor option
gave coherent captures while Datum remained a native Wayland/Vulkan application.
A later oversized wheel command exceeded the test controller's 15-second timeout;
the controller stopped its GUI and companions. This was not an application
failure. Its raw evidence is preserved, and the resumed test used shorter input
commands. No draft or Part was seeded through a private writer.

This is a two-resistor workflow check, not whole-library, PCB, manufacturing or
physical-desktop qualification. The separate schema-2 CLI validator issue
`dat-schema2-project-validation-chlc` remains unselected intake; it was not rerun
or claimed as passing here.
