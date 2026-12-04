# Native Project editing, Save and recovery

**Status: approved for implementation, 4 December 2026.** [PM072](../docs/decisions/PRODUCT_MECHANICS_072_PROJECT_WORKING_SESSION_SAVE.md) amends PM060 for interactive native Project editing. Production cutover requires the qualification below.

## What changes for the designer

Today an accepted design transaction goes through journal fsync, shard publication and a refreshed Project scene. File → Save already exists and acknowledges durable work. Under PM072 a designer edits one engine-owned working Project shared by its schematic, board, footprint, symbol and BOM views. Each completed edit updates that model and the affected views immediately. **Ctrl+S saves the working Project to its production files.** Timed autosave writes a separate recovery copy.

In the December cross-pane QA sequence, four rotations took about 20 seconds to commit and refresh. The corrected release allowed board selection during that interval. This measurement includes more than disk I/O. The migration acceptance test deliberately delays storage so that correctness is independent of the test machine. The structural review at revision `8021fcd6` identified two related problems: resolving a placed field across refresh and tracking a footprint drag through a completed write. A field gesture must retain its original object, field role and occurrence or PCB text element even after the Inspector follows another selection.

## Required behavior

| Action | Result |
|---|---|
| Rotate, place, move or change a design property | Validate and apply the typed operation to the working model. Each accepted gesture retains its existing undo granularity, provenance and inverse. Update dependent views, picking and inspection from the same working generation. A refused edit leaves the model and history intact. |
| Select, pan, zoom or switch panes | Respond from the displayed model. These actions create no design edit, dirty state or production save. |
| Undo or Redo | Operate across views, including across a Save during the session. Returning to the saved state shows clean. A divergent edit after Undo has its own identity even if it has the same history length. |
| Save | Capture a consistent working generation plus its history cursor. Publish all affected production shards and their corresponding journal state as one recoverable checkpoint. Show saving, success or an actionable error. A clean Save can acknowledge the existing checkpoint. |
| Edit during Save | Continue accepting input. Completion advances the saved marker only to the captured generation. A newer edit stays dirty; its selection, camera and live drag stay current. A second Save includes work accepted before that request. Serialize writes so an older completion can never supersede a newer save. |
| Close one of several views of the same Project | Preserve the shared working design. Closing a view with an unfinished tool follows that tool’s existing finish/cancel rules. |
| Close a dirty Project, its last editing view, or quit | Offer **Save / Discard / Cancel** for each affected Project. Save closes only after the final accepted state is durable. On failure or conflict keep the Project open and dirty. Discard abandons unsaved changes after the explicit choice. Cancel returns to editing. |

Project-owned edits in library and BOM views follow their owning Project. Independently managed shared-library assets retain their own save authority. Device preferences keep their own persistence lifecycle. A Project save does not create a managed Change or Release.

If Close overlaps a production Save, identify the generation already submitted and resolve its outcome before finalizing Discard. A completed explicit save remains the durable baseline. Discard abandons subsequent unsaved work; an uncertain write outcome keeps the session open until verified. Cancel withdraws the close request and leaves any independently requested save running. Invalidate or drain recovery jobs for a discarded session before closing it, so a delayed completion cannot reinstate discarded work.

## Recovery and failure

Use the reserved Global Preferences setting `datum.files.autosave`. The factory setting is **on, every 10 minutes**, with Off, 5, 10 and 30 minutes available. A changed working Project is eligible when the interval expires even during continuous editing. Capture a consistent generation in the background. Recovery does not overwrite production files, clear the unsaved indicator, or add an undo step. Turning recovery off stops future scheduled writes; disclose that the last explicit save is then the guaranteed recovery point.

Bind recovery data to the Project identity, saved base and working generation. Publish a complete recovery version before retiring its predecessor. A failed recovery write leaves the last valid version usable and reports the failure. After an abnormal exit, offer the last complete applicable version and the last saved Project. Opening recovery produces a dirty working session. If the saved base has changed externally, preserve the recovery copy for inspection or separate restoration; never overwrite that newer base implicitly. A successful save retires only recovery versions it covers. Explicit Discard retires recovery belonging to discarded work.

A failed or interrupted production save must reopen as the previous complete checkpoint or the new complete checkpoint, including matching undo history. Keep dirty working edits available for retry after a recoverable failure. Validate identity, expected durable revision, transaction tip and integrity under the existing engine writer lease. Detect a concurrent writer and preserve both the user's working state and the external writer’s result. Never hold the production writer lease for the entire interactive session.

## Engine and consumer boundary

The engine owns the working design, working history and saved checkpoint identity. Use the existing typed operations and validation for GUI, CLI and MCP. Working history records order, identity and undo at edit time; the explicit checkpoint persists the corresponding history without collapsing four rotations into one undo step. A save completion updates persistence status. Replacing a live view with the saved projection would invalidate later input.

All panes attached to a working session, including checks and previews, read its current generation. Detached CLI/MCP readers see the saved Project. Existing standalone mutating commands keep their durable-on-success contract; their writes participate in conflict detection. A future client explicitly attached to a working session must identify that session and distinguish accepting an edit from completing a save. Manufacturing or export must identify the generation used; a workflow that requires a saved input must offer Save before proceeding. Avoid mixing saved board data and working schematic data in one result.

## Migration order and review gates

1. **Ratify the durability boundary.** Amend PM060’s Save acknowledgment and immediate cold-reopen guarantee for interactive sessions. Reconcile Engine and native-format journal/recovery rules, the PCB and schematic tool contracts, the existing File → Save and close commands, Global Preferences activation and CLI/MCP success semantics. Preserve the writer lease, under-lock validation and existing durable history. Classify Project-owned preferences and shared-library edits by their actual owner before exposing the feature.
2. **Prove the engine boundary on existing Projects.** Open existing Projects without rewriting them merely on open. Exercise typed edits, undo, snapshots, concurrent writers, save interruption and cold reopen. Decide the checkpoint representation, compatibility with older writers, recovery retention/location and memory limits before enabling it on production Projects. A format change requires explicit versioning and a rollback path to a readable saved baseline.
3. **Deliver one end-to-end vertical slice.** Connect schematic field edits and board reference selection to the shared working session. Wire up Save, dirty status, recovery and close handling. Use a private copy of an ordinary Project. Extend adoption to other native edit paths before enabling the new default; mixing immediate writes and unsaved edits against the same files risks overwriting work.
4. **Qualify cutover.** Exercise every participating editor, supported external writer and recovery path. Measure input-to-frame latency, bytes written, journal flush, materialization and view-refresh times separately on a representative design. Owners review the evidence before the default changes.

## Acceptance scenarios

- Open a saved Project, rotate R3 Reference once, R3 Value twice and R2 Reference once, then click PCB R1 once. All four edits target their original fields. R1 stays selected. Before Save, a detached reader sees the original design; after Save, cold reopen sees all four turns with their individual history. Undo all four turns individually after reopening, then redo them in order and verify each field and the final saved state.
- Hold a save after its snapshot is captured. Rotate a footprint, start dragging it, and let the save finish while the button is down. Pickup point, angle and selection stay stable. Drop, verify dirty status, undo and redo, then save again. Cold reopen after each save matches exactly the generation that save captured.
- Repeat under continuous edits with timed recovery on and off. Kill the test process during recovery and during production publication. Verify complete recoverable versions and the last saved files independently. Recover an unsaved design, then explicitly Save it.
- Exercise disk-full, unavailable target, external change, repeated Save, edit during close, and each close choice with multiple panes and Projects. Hold a production save and a recovery write across Close, exercise Discard and Cancel, then reopen. Verify the last completed explicit Save and confirm that no discarded session reappears as recoverable.

### Review references

- [Engine transactions](ENGINE_SPEC.md) and [PM060 writer ownership](../docs/decisions/PRODUCT_MECHANICS_060_PROJECT_WRITER_OWNERSHIP.md)
- [Global Preferences descriptor catalog](GLOBAL_PREFERENCES_V1_DESCRIPTOR_CATALOG.md) and [Foundation manual workflow contract](FOUNDATION_MANUAL_WORKFLOW_CONTRACT.md)
- [PM038 optional revision control](../docs/decisions/PRODUCT_MECHANICS_038_REVISION_RECOVERY_AND_PRODUCT_BASELINE.md) and [native format](NATIVE_FORMAT_SPEC.md)
- Native GUI QA task `dat-ftw3`, release `69ceb684`, recorded at `8021fcd6`. Migration specification task `dat-br4w`.
