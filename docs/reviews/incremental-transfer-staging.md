# Incremental initial PCB-transfer staging

`dat-incremental-pcb-transfer-overlap-hrqf` repairs the GUI default which reset
initial transfer to the origin on every review. The GUI now stages new packages
5 mm beyond the rightmost existing package origin, retaining zero for an empty
board. Qualified BoardRoot positions and checked integer arithmetic determine the
review request; malformed/unavailable positions or overflow refuse. The canonical
transfer planner, mutation/journal path, explicit-origin API and existing package
identities, bindings and geometry are unchanged. This is staging, not footprint
packing or a clearance guarantee.

PM059 candidate is exact tree `cba26df7449364d56dba272f5619dfad4cb68e4d` on
base `dbfa834de4548e9071d7d3e0f046c6f95a8d3231`; the source-pin record began
against the earlier governance base `215eff40`. The sole changed Rust source is
`runtime_board_transfer.rs`.
Local evidence is `.datum/scratch/incremental-transfer-qa/`: source/build pins,
`demonstration.json`, `starting-project.json`, `gui/commands.txt`, native captures,
Board snapshots, persistence results and raw logs. The original real GUI failure
is retained in the earlier QA013 real-T `r2-transfer-board.json`: R1 and R2 both
at the origin.

The starting project is a hash-bound copy of the real-catalog configured resistor
project created through ordinary component selection, mapping, placement and Save
in the accepted search proof. The production GUI was launched with `--project-root`
for that project in the existing isolated native Wayland/Vulkan Weston envelope;
root thread `01a1ed29-fac2-7ff1-be9a-524032737844` performed ordinary input.
There was no injected tool/review state or test-only approach path.

The run used Edit → Transfer, explicit source preparation and first transfer;
Place Component → complete configured Part selection → R2 placement; then the
incremental review, Close, reopen and Transfer. Inspected first/incremental review
and Board captures show the ordinary path. R1 remained at (0,0), R2 appeared at
(5,000,000 nm,0). Every previous Board entry and R1's component-instance hash
remained unchanged. Close preserved all 49 then-saved JSON files. Ctrl+Z restored
the exact preceding Board; Ctrl+Shift+Z restored the exact transferred Board.
Save and cold reopen retained that Board and all 54 saved JSON files, excluding
terminal runtime contexts. Owned processes stopped and runtime cleanup completed.

Two focused staging/refusal tests passed; the guarded release build passed without
Rust compiler warnings. Source health passed for 4,212 files. Existing canonical
transfer safety proof retains its scope; the one GUI change does not add CLI
behavior, ECO, importer/converter support, full-library, physical-desktop or DRC
qualification. No new visual controls or visual-authority changes were introduced.

Reviewed runtime hashes:

- `datum-gui`: `3b54e6e0f374b52855f4d48302266651c3afa8e03afbf01623dad9d585efdbe6`
- `datum-eda`: `5c2ea7e39f13ae3da55f3f8612b949c6552168b89e289ea135a80ea7c92eba7a`
- `eda-engine-daemon`: `b1ae3420331e601b4f67aa4f0d35f637f8c2c8f2d4f32687bc59ba70183f76cc`

Independent review: thread `01a1f764-5009-7e70-8e86-f276c7a403b6` returned PASS
for that exact candidate and its demonstration under PM059. It independently
checked source/binary provenance, replayable ordinary approach, seven required
captured states against unchanged transfer authority, prior Board preservation,
Cancel/history/persistence and cleanup. No in-scope product defect was found.
The reviewer requested the factual base distinction above; it changes no product
source or demonstration. The task closes and lands with this record.
