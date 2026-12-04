# PM072 — Native Project working sessions and explicit Save

Approved for implementation by the owner on 4 December 2026. Applies to interactive native Project editing. The migration specification governs cutover and acceptance.

PM060's immediate cold-reopen durability rule applies to detached write commands. In an attached editor, accepting a typed edit changes the shared in-memory design and its undo history. The saved revision advances when explicit Save successfully publishes the captured design and matching history. Recovery writes are independent. A detached reader sees the latest complete saved revision. A concurrent external write is checked under the existing writer lease before publishing.

Use a crash-recoverable checkpoint across production shards, the journal and the undo cursor. Preserve the last complete saved revision during interruption and refuse conflicting publication. Qualify reopening and undo/redo with existing native projects before enabling the new default. Keep the existing save path available during migration. A change to the on-disk format or old-writer compatibility requires an explicit version boundary.

An explicit Save stages a versioned redo intent (`datum-project-save-checkpoint-v1`) within the existing legacy writer fence. Interrupted publication requires a checkpoint-aware engine to finish recovery under the writer lease. Earlier engines check that fence before acquiring their writer lease. An older process already waiting for the lease may have passed that check. Before enabling checkpoint publication for a Project, finish or stop any earlier editor, daemon or command still accessing it. On interruption, reopen once with the checkpoint-aware engine to complete publication before returning to an earlier build. Once publication completes, earlier readers and writers can use the ordinary native v1 journal and integrity records.

See [Native Project editing, Save and recovery](../../specs/PROJECT_SAVE_MIGRATION_SPEC.md) for close choices, recovery preferences, cross-editor ownership and acceptance scenarios.
