# Component preparation stays inside Place Component

Task `dat-picker-inline-preparation-5oi3` follows the owner’s R_US/0805 QA report.
Choosing a footprint previously transferred focus to a new Library Browser pane.
The retained component draft now owns its existing project-format and exact-revision
reviews inside the shared movable/resizable Component form. Existing qualified
review controls, explicit acceptance, canonical transactions and source guards are
reused. Standalone Library reviews retain their surface.

The chooser stays visible through candidate retention. Cancel returns its search,
selected footprint and parent draft; returning from review restores actionable
focus. The shared single-line controller handles review fields. Labels distinguish
continuing setup from actually placing the component, and explain that separately
confirmed preparation remains saved.

Candidate exact tree `2b6f44ec33409eeb93263aa4b32e41c43bb4e159` is based on
`6c30bb13724747565565c4db9a48e13ef18ba51d`; ten Rust sources are pinned in
`.datum/scratch/picker-inline-preparation/candidate-sources.json`. The matching
release GUI build passed without Rust compiler warnings. Five focused renderer
checks passed, including qualified actions at 900×700/560×600 and ownership
exclusion for unrelated/retired reviews. Initial test compilation used an unavailable
serde_json macro; it was corrected with the existing LibraryJsonValue facade,
without a dependency. Both raw test logs are retained.

Root thread `01a1ed29-fac2-7ff1-be9a-524032737844` performed ordinary input in the
existing isolated native Wayland/Vulkan Weston envelope against the installed
catalog. Fresh native projects were created through the public CLI, then opened
by the production GUI through `--project-root`; no injected review/tool state or
test-only approach path was used. `project-new*.json`, `launch*.py`, the raw GUI
results and command transcripts retain that provenance. The owner’s display and
QA_TEST_02 were not used.

Attempt one is explicitly **FAIL** in `demonstration-1.json`: the driver mistook a
still-open Symbol review for the placement-ready form and subsequently canceled
the draft. Late capture names are not placement/history evidence. The reviewer
classified drive misuse; a keyboard defect or keyboard PASS was not established.
Valid completed subchecks remain scoped to the unchanged candidate: same-host
wide/narrow review composition, fixed actions, retained Cancel/retry choices and
unchanged 5/18/30-file snapshots. Already accepted preparation and retained
candidates remain saved after later Cancel.

Attempt two is **PASS** in `demonstration-2.json`: ordinary `resistor` search and
scroll to `R_US`, value `10k`, `R_0805_2012Metric` selection, inspected Preview/Apply
for each existing review, explicit pin mapping, then the actual Place Component
action and schematic click produced `R1`. All ten chooser/review/draft captures
bind one native Form window. The underlying workspace kept Board and Schematic;
no Library pane opened or took focus. Undo removed R1 without changing other sheet
fields; Redo restored the exact placed sheet. Save/cold reopening preserved all 41
saved JSON files (terminal runtime contexts excluded). Public resolver queries
and persisted Part/Footprint/map agree with `R_US`, `10k`, normal 0805 and 1→1/2→2.
Both owned envelopes stopped and removed their runtime directories.

The change fixes the involuntary context switch and lost chooser state. Existing
raw review detail, separate first-use confirmations, manual mapping and result-list
viewport reset remain usability limitations; this is not acceptance of overall
workflow simplicity. It adds no automatic PCB placement, new format, transaction,
source conversion, attribution policy, accessibility or full qualification claim.
The engine’s accepted review/history safety proof retains its original scope.
Peer idle-worker and resource-tool changes landed independently; their work was
preserved and never swept into this change.

Reviewed binary hashes:

- `datum-gui`: `4028ed9c8f5852a7ea569e99504ba27f9287061873ddf1b21305dbcfba1a402a`
- `datum-eda`: `5c2ea7e39f13ae3da55f3f8612b949c6552168b89e289ea135a80ea7c92eba7a`
- `eda-engine-daemon`: `b1ae3420331e601b4f67aa4f0d35f637f8c2c8f2d4f32687bc59ba70183f76cc`

Independent review: thread `01a1f764-5009-7e70-8e86-f276c7a403b6` returned PASS
for the exact candidate, frozen restorative DoD and applicable PM059 floor. It
verified pins, replayable approach, actual placement, retained controls, persistence
and cleanup. Attempt one remains FAIL. Raw review detail and result viewport reset
are classified as out-of-scope usability follow-ups; deliberate manual mapping is
not itself a defect. Overall workflow simplicity is explicitly not accepted.

Remaining presentation/usability intake: `dat-picker-first-use-usability-nkjm`;
this is separate from the closed restorative task and grants no implementation.
