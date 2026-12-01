# Agent operational procedures

Status: active task-specific reference. Read the applicable section before its
action; this document is not mandatory startup reading. CLAUDE.md controls doctrine,
PM059 controls delegated routing, and AGENTS.md is the compact execution entry.
This consolidation preserves procedures without creating a competing authority.

## Reading map

- Tracker/claims: Issue tracker below; load the applicable workflow/claim section
  of `docs/PROJECT_STATE_POLICY.md` before a transition. Ordinary roadmap queries
  use its Standard Commands section; PM059 applies to delegated boundaries.
- Commits: Commit discipline below.
- Specification/research edits: Specification governance below and the owning
  evidence route; use its verified baseline, affected-delta review and same-change
  reconciliation below.
- Rust proof/formatting: corresponding sections below.
- Performance requirements: Numerical provenance below; no invented budget.

## Procedure ownership

| Concern | Existing detailed owner | Controlling authority |
| --- | --- | --- |
| Task/completion queries and concise presentation | [Project-state Standard Commands](PROJECT_STATE_POLICY.md#standard-commands) | PM025, amended by PM059 |
| Claims, transitions and synchronized closure | [Project-state workflow/claim contract](PROJECT_STATE_POLICY.md#work-item-workflow) | PM025 |
| Owner boundaries and delegated review/continuation | [Project-state delegated routing](PROJECT_STATE_POLICY.md#delegated-decision-routing-and-delivery-rhythm) | PM059 within its exact appointment/scope |
| Beads commands and safe commits | Tracker/commit sections below | CLAUDE.md and the shared-worktree rules |
| Verification cost and grant persistence | CLAUDE.md verification/delivery rules; selected completion contract | PM059 and required acceptance |
| Cargo resources and selected formatting | Rust sections below | Existing guarded-build and formatting policy |
| Specification/route integration and numeric provenance | Specification section below | Ratified product/decision authority, including PM051 |

Startup files retain essential prohibitions and entry commands. Detailed recipes
link to the owners above. This table changes no grant, decision boundary, gate,
review independence or product requirement.

## Issue tracker: beads (`br`)

Datum tracks bugs, feature ideas, and technical debt with
**[beads_rust](https://github.com/Dicklesworthstone/beads_rust) (`br`)** — an
agent-native, in-repo tracker. The point is **capture-now, fix-later**: when you
trip over a bug or think of an improvement mid-task, file it in five seconds and
keep going. Don't derail the work you're on to chase it.

- Canonical record: `.beads/issues.jsonl` (git-tracked; this is what every agent
  shares). The SQLite DB (`.beads/beads.db`) and merge/daemon artifacts are
  gitignored — per-machine, non-canonical, never commit them.
- ID prefix: `dat` (e.g. `dat-terminal-focus-authority-6aw`).

### Use `br` only — never `bd`

Upstream `bd` (Go/Dolt) is **storage-incompatible** with `br` and has been
uninstalled. Both auto-discover `.beads/` by walking up the tree, so running
`bd` in this repo would try to write a Dolt store into `.beads/` and **corrupt
the workspace**. Do not install `bd`. If `br` is missing, install the prebuilt
binary from the beads_rust GitHub releases (crates.io is unavailable in this
environment, so `cargo install` will not work).

### Essential commands

```bash
br ready --limit 10            # discovery only, never selection or authorization
br list --status open --limit 10 # bounded discovery; narrow filters before paging
br list --all --id <id> --format csv --fields id,title,status,assignee # current status
br show <id>                   # explicit full record, including accumulated history
br search "keyword"            # full-text search

br q --labels roadmap:intake "short thing I just found" # quick capture -> prints ID
br create "Title" -t bug -p 1 --slug my-slug --labels roadmap:intake -d "..."
br update <id> --claim                                  # task ownership; milestone work also synchronizes Frontier
br close <id> --reason "landed in <commit>"             # finish it

br dep add <issue> <depends-on> -t blocks   # <issue> waits until <depends-on> closes
br dep add <issue> <depends-on> -t related  # non-blocking link
br blocked                                   # what's waiting on something
br sync --flush-only                         # export DB -> issues.jsonl (before commit)
```

For routine task pickup, filter the existing JSON response before it enters the
agent context (replace `<id>` with the assigned task):

```bash
br show <id> --json | jq '.[0] | {id,title,status,assignee,description,acceptance_criteria,prerequisites,agent_context,dependencies,updated_at}'
```

Inspect `notes` or specific `comments` only when the grant, latest result or blocker
lives there; omitted history is not waived authority. Full records and repository
ledgers are storage, not startup reading. Read a contract once on pickup and reuse
the verified unchanged context; reload affected fields when it changes. Use the
fresh selector for milestone selection and current task/dependency records for
ownership and blockers; a status-only view does not establish them. Progress
updates report delivered behavior, proof and blockers; handoffs point to the task,
owned files and exact next action rather than copying its history.

- **Types:** `task`, `bug`, `feature`, `epic`, `chore`, `docs`, `question`
- **Priority:** `0`–`4` (P0 critical … P4 backlog) — numbers, not words
- Classify at creation: incidental findings and routine tasks use `roadmap:intake`;
  the label grants no execution or priority. The owner or a verified manager may
  authorize the routine task under PM059. Milestone work uses `roadmap:frontier`
  in the synchronized Frontier transaction. Missing or conflicting roadmap labels
  invalidate the selector.
- **Attribution (audit trail):** set once per session so `br` records who acted —
  `export BR_AGENT_NAME=codex BR_HARNESS=codex-cli BR_MODEL=<model>` and pass
  `--actor codex`. (These are `br`'s audit fields only; they are **not** git
  commit attribution — see the commit rules below.)

### Working pattern

1. **Start:** for routine work, record the direct-owner or verified-PM bounded grant,
   implementer and owned paths in one task; claim/export before editing. For
   milestone work, use `project_status.py next/details` and synchronize its
   structured Frontier/beads claim. `br` status or priority alone grants nothing.
2. **Discover:** hit a bug or debt? `br q --labels roadmap:intake "..."` (or
   `br create ... --labels roadmap:intake`) and keep going.
   Wire a dependency if it blocks/relates to other work (`br dep add ...`).
3. **Finish:** `br close <id> --reason "..."`, citing the commit where it landed.
4. **Before committing:** `br sync --flush-only` so `issues.jsonl` reflects your changes.

If session messaging fails, use the existing task record: note the failed channel,
any exact missing decision and the action it blocks, then export. Continue the
nonconflicting work covered by an existing valid grant; do not seek reapproval or
ask the owner to relay it. At work boundaries the PM checks shared task updates,
including blocked tasks, and records pending decision dispositions there. A queued
request is not permission, successful message delivery or independent review.

### Project-state procedure owner

[PROJECT_STATE_POLICY.md](PROJECT_STATE_POLICY.md) owns task/completion query
presentation, fresh invocation and failure handling, completion-step selection,
owner-boundary routing, lifecycle/authorization and synchronized claim transitions.
Use its [Standard Commands](PROJECT_STATE_POLICY.md#standard-commands),
[delegated routing](PROJECT_STATE_POLICY.md#delegated-decision-routing-and-delivery-rhythm)
and [Claim Contract](PROJECT_STATE_POLICY.md#claim-contract). PM025 and PM059
remain controlling; this command recipe does not restate a competing procedure.

PM059's one-task rule governs routine assignments; Frontier transactions govern
milestones. Do not make a routine fix another roadmap project. Export with
`br sync --flush-only` before landing
tracker changes. Implementation and review evidence remain separate from intake.

---

## Commit discipline (multiple agents work here in parallel)

Codex and Claude sessions run concurrently in separate terminals. The cardinal
rule: **commit only your own work — never sweep up another agent's in-flight
changes.**

- **Stage explicitly.** `git add <the-files-you-changed>` plus
  `.beads/issues.jsonl` if you touched the tracker. **Never** `git add -A`,
  `git add .`, or `git commit -a` — you will clobber another session's uncommitted
  work. Run `git status` first and confirm what you're staging.
- **Shared visual lane (owner transfer 2026-11-16, AMENDED 2026-11-22).** The
  2026-11-16 transfer gave Codex the former Claude responsibilities, including
  every `docs/gui/prototypes/*.html` file, within existing bounded grants; the
  owner released that exclusivity on 2026-11-22. The folder is now a SHARED lane
  owned by neither session. Preserve prior producer provenance and unrelated
  prototype states. The normal staged gate still fails closed and requires
  `DATUM_VISUAL_TRUTH_LANE` set to one of the authorized values `codex` or
  `claude`, declared by the committing session only; do not store it in shared
  configuration, and do not set it to pass the gate without an authorized
  assignment -- that is a bypass, not a lane. Required visual/source/workflow
  review and evidence reconciliation remain; neither the transfer nor its
  amendment supplies acceptance or hook bypass.
- **A tripped gate stays with the responsible lane.** If an agent's own
  out-of-lane edit makes evidence traceability, parity, golden, digest, or other
  governance checks fail, that agent must report the failure and hand the edit
  back to the owning lane. It must not refresh authority digests, update parity
  manifests/goldens, bless output, or otherwise absorb the failure to make the
  gate green. Refresh-authority records only an authorized, fully reviewed
  owning-lane change; it never launders a lane violation.
- **Direct to `main`.** No feature branches, no pull requests (single-author
  project; PRs block in-flight work). Sequence large work as multiple small
  commits on `main`. PM065 reconciles protected-policy review with this workflow:
  cite actual owner authorization and independent review in the existing task;
  CODEOWNERS is an ownership map, not evidence of approval or remote protection.
- **No attribution of any kind.** Do **not** add `Co-Authored-By`, `Generated with`,
  or any trailer crediting an AI service. This is a hard rule from `CLAUDE.md`'s
  attribution policy and overrides any tool default.
- **No one-line commit messages.** Every commit must have a conventional subject
  (`fix(viewport): …`, `docs(gui): …`, `chore(tracker): …`) followed by a
  substantive body. A subject alone is never sufficient, including for small,
  documentation-only, tracker, governance, and mechanical commits.
- **Required commit body.** Explain the problem or reason, the concrete change,
  and the verification performed. When governed work is involved, also name the
  Frontier completion-step ID, relevant decision/spec boundary, dependency or
  licensing impact, and the `dat-…` issue ID. A future contributor must be able
  to understand the outcome and why it was safe without reconstructing it from
  the diff. Do not use vague descriptions such as "fix terminal," "update code,"
  "address feedback," "cleanup," or "complete next step."
- **Milestone and closure commits.** Explicitly state the acceptance criteria
  satisfied, important boundaries deliberately left unchanged, exact test/check
  outcomes, and whether the referenced issue advances or closes. Governance-only
  commits must identify the owner disposition and the resulting canonical next
  step or authorization.
- **Destructive git** (force-push, history rewrite, `--no-verify`) requires the
  owner's explicit say-so first.

A typical end-of-unit sequence:

Bind review and affected checks to the proposed commit, not another session's
unfinished work. For source-health proof in a shared dirty tree, use an isolated
copy of that candidate with the existing `check_source_health.py --root <path>
--base-ref <base>` command; retain full-checkout CI discovery. Reuse adequate
checker regression proof unless changing the checker/policy itself. Run the
affected Rust behavior checks and inspect the ordinary workflow; a green
structural battery alone does not establish feature delivery.

```bash
git status                                   # see what changed; confirm ownership
br sync --flush-only                         # if you touched the tracker
git add path/to/your/files .beads/issues.jsonl
git commit                                   # write a subject plus substantive body; no attribution trailer
```

Use this minimum message structure (without attribution trailers):

```text
<type>(<scope>): <specific outcome>

Problem:
<what was incorrect, missing, unsafe, or blocked>

Change:
<what behavior or ownership changed>

Proof:
<tests, checks, builds, or owner evidence>

Roadmap:
<Frontier step, governing boundary, and dat-… issue impact>
```

## Dependency boundary

Product Mechanics 029 is controlling. Do not add, fetch, vendor, link, or
otherwise introduce a new third-party code dependency unless the project owner
has first ratified that exact dependency and its license obligations in a
numbered decision. A task marked ready, an implementation specification, a
permissive license, or a general instruction to proceed is not approval.

The terminal has no third-party implementation exception: its emulator core,
VT/state model, PTY/session layer, and fallbacks are Datum-owned. Other
terminals are behavioral references only. Run
`python3 scripts/check_dependency_authority.py` before landing dependency or
terminal work.

## Verification discipline

**Make every proposed test justify the decision it will enable.** Follow
[CLAUDE.md — Verification must earn its cost](../CLAUDE.md#verification-must-earn-its-cost).
State a brief rationale per cohesive batch, reuse adequate evidence across
handoffs, and keep raw output out of working context. No new approval workflow
or test ledger is required. Required acceptance and commit checks remain in force.

During iteration, select the affected unit/integration target and relevant safety
checks. Use `bash scripts/run_drift_gates.sh` (or `--focused`) for structural checks;
it does not compile Cargo targets. Reserve `--full`, workspace health, broad native
campaigns and statistical acceptance runs for a PM-designated major milestone.
The Alignment workflow's explicit `full_qualification` dispatch selects that mode;
ordinary pushes and pull requests run focused checks. Keep final tests and matching
application builds on a consistent guarded configuration and retain full logs with
their actual exit status. Reuse unchanged-input evidence at its accepted scope;
batch corrections before the next complete milestone proof. No additional ledger
or per-edit approval/qualification record is required.

For a changed UI control, identify its governing prototype state, viewport and
scale; inspect the relevant DOM/CSS and the native image in that same state.
Exercise the actual control and verify its visible effect and, where applicable,
persistence after reopening. Accessible-node coverage and passing test counts
alone do not establish visible usability. Record this focused comparison and
behavior check in the existing task and include them in its one independent
review; this requires no new receipt, schema or broad qualification campaign.
For the reusable Preferences capture command, see the
[reference-image routine](gui/reference/README.md#preferences-routine-nativereference-check).

**Evidence records state their own retention honestly.** Keep these conventions
whenever a review record references evidence or binds an acceptance hash:
- Evidence archives (`*.tar.xz` and similar per-run artifacts) are machine-local,
  prunable retention identified by their SHA-256; they stay gitignored and
  uncommitted. The committed JSON receipt — per-entry manifests, hashes, and
  review outcomes — is the durable evidence of record. A record must never
  describe an ignored or uncommitted path as "committed" or "retained" in-repo.
- Frozen executable copies are temporary runnable proof, not indefinite durable
  evidence. Retain active candidate binaries through review and landing. At lane
  closure, retire obsolete rebuildable copies under recorded ownership and an
  exact file manifest; retain source commits and pins, logs, captures, journals,
  dependency metadata (`.d`), hashes and review records. Record which executables
  were retired without rewriting historical verification indices. Preserve
  explicit owner holds, wire proof and other sessions' claims.
- Independent-review receipts must carry the reviewer's session/thread id, not
  only a role path such as `/root/closeout_review`, so reviewer and manager
  distinctness rests on an identifier rather than assertion.
- Bind acceptance hashes to the actual reviewed candidate artifacts. If a receipt
  covers regenerated state files, hash those after regeneration. Unrelated tracker
  changes do not invalidate an unchanged product candidate or require its replay.
- Maintain candidate, findings and disposition in the existing task record, with
  distinct reviewer/manager identities. Store raw logs once. Routine substeps need
  no separate reconciliation, review and acceptance files. Preserve genuinely
  distinct review obligations; do not merge reviewer and implementer roles.

## Rust build resource discipline

Datum's verification workload is larger and more concurrent than Cargo's
generic development defaults assume. Treat compiler output as a bounded
resource, not an unowned side effect.

- Run full-workspace, proof, Clippy, release, compatibility, and GUI-smoke Cargo
  commands through `python3 scripts/run_cargo_guarded.py --workload proof --
  cargo ...`. The guard serializes expensive compilation, performs disk
  preflight, and disables incremental state for one-shot proof work.
- The host's retention ceiling, shared build lock, and maximum number of
  disposable task targets apply across linked worktrees and task policies.
  Set the host ceiling in the primary checkout's
  `scripts/cargo_resource_policy.local.json`. The capped guard checks before
  launch, during execution, and again before reporting success. Between checks
  a write can exceed the ceiling. It stops its build if accounted output
  exceeds the limit or the filesystem loses its reserved free space.
  Private runnable workspace copies count toward the same ceiling, with
  hardlinks counted once; adjacent databases and evidence are not cache.
  Both selected-target and retained-output measurements exclude non-build data
  in mixed fixture collections. Complete Cargo profile caches remain charged;
  compiled artifacts and retained ELF binaries outside profiles also count.
  This classification changes no deletion authority, and whole-filesystem
  free-space reserves still include all data on disk.
  Retire owned obsolete output at an idle boundary with the existing cache
  manager. Protected or mixed-ownership output is never deleted to satisfy the
  ceiling; resolve its ownership explicitly. Do not bypass the guard, raise the
  configured limit or move executables outside accounting to continue a build.
- Focused edit/check cycles may use `--workload interactive`; this preserves the
  caller's incremental-compilation choice while retaining serialization and
  resource checks.
- Never place a proof `CARGO_TARGET_DIR` under `/tmp`. Datum's `/tmp` is a small
  tmpfs reserved for fixtures, sockets, logs, screenshots, and source clones;
  Rust artifacts belong on the disk-backed project filesystem.
- Never launch parallel Cargo proof builds, even with separate target
  directories. Run non-compiling Python gates concurrently if useful, then run
  expensive Rust proof commands serially.
- Never clean or sweep the shared target while any Cargo or rustc process may be
  active. Disposable proof targets must have explicit ownership and cleanup on
  exit; shared-cache cleanup happens only at an observed idle boundary.
- Keep the current QA release and inputs required to reproduce the current
  benchmark. Use Git for historical builds and versioned library assets.
  Put generated QA files under the checkout’s ignored task scratch directory.
  Create disposable database copies there and remove them on success or failure.
  Use an external destination only when the owner requests one. Record the
  commit, input hashes, measurements and outcome. A completed benchmark or QA run does not justify
  retaining its executable, full database copies, or a blanket hold on its
  directory.
- Keep the matching debug/release binaries needed by active QA; do not accumulate
  a full executable archive for every completed lane. Include retirement of
  superseded copies in lane closure, using the exact manifest, an idle build
  boundary and checks that selected executables are unused. This grants no
  automatic deletion of another session's artifacts or retained evidence.
- Keep new Cargo output and retained proof binaries under repository `target/`.
  Register managed `target/qa/<bundle>` proof with `manage_cargo_cache.py
  --retain-proof-build`, recording `--owner`, `--session`, `--issue`, `--reason`
  and `--pending-proof`. After proof resolves and ownership is released, use
  `--resolve-proof-build` with the same owner/session and `--result` plus
  `--provenance`: that command records the outcome and retires its binaries.
  Retained `.d` and evidence remain. A blocked retirement records its residue;
  remove the stated blocker and retry the same resolution command. Immutable
  attempt receipts preserve earlier unlinks across retries. Closure is not done
  while an unexplained obsolete build remains.
- Any new shell proof runner that compiles Rust must use the guarded runner and
  pass `python3 scripts/check_cargo_resource_policy.py`.

## Rust formatting discipline

Cargo's apparent file arguments are not a safe scoping boundary: arguments
after `cargo fmt --` are forwarded to rustfmt while Cargo can still discover
and format other workspace targets. In a shared worktree that can silently
rewrite another session's files.

- For selected files, use `python3 scripts/format_rust.py <file.rs>...`. It
  formats each source through stdin and writes back only the exact paths named.
- Never use `cargo fmt -- <file.rs>...` or invoke mutating workspace-wide
  formatting while another session may own dirty Rust files.
- Use `python3 scripts/check_rustfmt.py --staged` for a non-mutating staged
  check. Whole-workspace `cargo fmt --all -- --check` remains allowed because
  `--check` cannot modify the shared worktree.
- Before and after any formatting mutation, inspect `git status --short` and
  confirm that every changed path belongs to the current session.


## Specification Governance (controlling)
Core principle: **no orphaned specs — in coverage OR in sequence.** Every active
specification, contract, or decision record must be (a) tracked and classified,
and (b) placed in the ordered roadmap so its position, dependencies, and next
action are derivable. A doc that exists but is not tracked is a governance
defect; a doc that is classified but not woven into the roadmap frontier is a
**roadmap orphan** — equally a defect, and the specific failure this project has
repeatedly paid course-correction time for. Writing a spec is not finished until
the next agent can find where it sits and what comes next.

When you CREATE or REFINE any spec / contract / decision record, in the SAME
change you MUST:
1. Add or update its status row in `specs/PROGRESS.md` (current vs target).
2. Classify it in `specs/spec_governance_manifest.json`
   (`class`: `governed` / `doctrine` / `pending` / `historical`), enforced by
   `check_spec_governance.py` (coverage + classification).
3. Register any inventory shapes it defines in
   `specs/spec_parity_manifest.json` (enforced by `check_spec_parity.py`).
4. If it ratifies mechanism, it must be a numbered decision record in
   `docs/decisions/`, not a loose doc or an `OPEN_QUESTION_RESOLUTIONS` entry.
5. Weave it into the **Active Frontier** at the top of `specs/PROGRESS.md`: give
   it an ordered position with its dependency (what must land first), what it
   unblocks, and its state. A spec describing future work that does not appear in
   the Active Frontier is not done being written.

**Research/prototype evidence is part of specification governance.** Before
drafting, modifying, reviewing, or implementing a specification or decision,
inspect the complete route in `specs/evidence_traceability_manifest.json`.
Use an identifiable previously reviewed baseline for unchanged members; read the
changed artifacts and affected clauses/consumers. Record the reused baseline and
review boundary concisely in existing task evidence. Review the full route when
no adequate baseline exists or a change affects meaning across its members.
The digest covers evidence and consumers: changing either side requires actual
review and deliberate same-change reconciliation. A matching digest alone never
establishes review, and protected-file ownership remains unchanged. Every Markdown
artifact under `research/` and every `docs/gui/prototypes/*.html` file must have
exactly one owning route. Code/runtime incompleteness or drift never overrides a
ratified decision or controlling visual source. If sources conflict, preserve
the higher authority, record the conflict, and reconcile it through the normal
owner/decision transaction rather than inventing a replacement from memory.

**Roadmap wayfinding:** use the single
[project-state procedure owner](PROJECT_STATE_POLICY.md#standard-commands).
That policy defines `next`/`details`, concise human presentation, fresh queries,
selector failure, owner/PM059-delegated boundaries and step selection. The
structured Frontier, generated projection and beads export must stay synchronized;
see its [same-change checklist](PROJECT_STATE_POLICY.md#same-change-checklist).
These specification recipes do not create another current/next ordering.

Behavioral invariants are enforced by the PG-* proof gates
(`run_migration_proof_gates.sh`) and the write-fence gates
(`check_schematic_private_writers.py`, `check_daemon_write_parity.py`,
`check_resolver_raw_loads.py`, `check_spec_parity.py`). There is NO per-doc
enforcement ledger and no doc-string pinning gates: gates lock behavior in
code, not prose in docs.

Authority ordering (lower layers must not contradict higher ones; on conflict
the higher layer wins and the lower doc is the one to fix):
1. `CLAUDE.md` — operational instructions
2. `docs/DATUM_PRODUCT_MECHANICS.md` + `docs/decisions/` — product doctrine
3. `docs/contracts/` — domain tool contracts
4. `specs/PROGRESS.md` — status truth

### Numerical performance requirements must have an evidentiary basis

A measured baseline, an aspirational target, and a binding acceptance budget are
different things. Label them explicitly. Never invent a number to complete a
specification, present a proposed target as measured capability, or promote a
guideline into a development gate merely through repetition, review or approval.

Before a numerical performance threshold becomes blocking, its controlling
specification must cite its derivation, supporting representative evidence,
applicable hardware/backend/workload configurations, measurement limitations,
and review conditions. Establish the observed baseline with a pinned stable
candidate, verified input/output, complete metric boundaries, instrumentation
effects, sample counts and per-trial variability. Reuse adequate evidence. Budget
selection additionally needs a product rationale: responsiveness, supported-host
expectations and explicit headroom or improvement assumptions. Neither observed
performance alone nor owner approval supplies a missing technical derivation.
If a defensible figure cannot be established, leave it undecided and nonblocking
pending a disposition by the authorized owner or standing project manager; do not substitute another arbitrary value.

Review the provenance of an existing threshold before organizing a repair around
it. Missing provenance requires a specification correction and authorized decision-maker disposition,
not silent relaxation or an assumption that implementation must eventually meet
it. Preserve actual measurements and correctness obligations. Audit adjacent
CPU/GPU/resource thresholds separately; discovery of one unsupported figure
does not authorize changing all others.

Investigations require a bounded effort and a product decision point. Repeated
qualification failure must trigger review of both implementation and requirement
feasibility, including the value of further work relative to deferred product
functionality. Approval of successive bounded experiments must not become an
unlimited optimization campaign. Inconclusive evidence is an allowed outcome,
not automatic authorization for another experiment. Routine setup failures must
remain distinguishable from measured results; execution recovery remains within
the owner's actual authorized scope.

Record corrections in the controlling decision/specifications, roadmap and
active-agent handoff together. A historical numeric failure stays in the record,
but its interpretation must follow corrected authority; do not claim a withdrawn
threshold was met. See the
[GUI budget provenance incident](reviews/gui-performance/baseline-budget/budget-provenance-incident.md)
for the motivating evidence, owner-reported impact and correction handoff.
