# PM061 — Effective Padstack Process Geometry

Status: ratified by the appointed manager under the confirmed exact owner
process-policy delegation; independently reviewed policy, implementation pending.
Roadmap: `EFFECTIVE-PADSTACK-PROCESS`, `dat-effective-padstack-process-vgno`.
Authority: the owner's exact confirmed process-policy delegation, recorded in
`docs/reviews/workflow-delivery-rollout/effective-process-owner-delegation.json`.
This is a new disposition under that delegation, not a historical owner reply.

## Purpose and scope

One engine service resolves native mask and paste apertures. Library inspection,
explicit placed materialization, checking, rendering and manufacturing consume
that result. A raw payload query alone does not deliver this feature. Reads never
select defaults, adopt capabilities, change profiles or rematerialize placements.
PM008, PM057 and PM058 continue to govern source identity and exact transforms.

<!-- REQ:EFFECTIVE-PROCESS:PROCESS-P01 -->
## Selection, inheritance and basis

A Footprint may author a separate typed `process_basis` selector: `inline`,
`ipc_basis`, or `project_profile`. Preserve `process_aperture_policy` as existing
descriptive string metadata; do not parse `ipc_derived` or other strings as a
selector. An absent selector supplies no inheritance authority.

An inline basis contains concrete non-inheriting mask/paste policies, an explicit
paste ratio in ppm and authored provenance. An IPC selector uses the Footprint's
existing structured `ipc_basis` values. Nonnegative mask expansion and paste
reduction produce their declared positive and negative offsets respectively;
reject malformed signs instead of repairing them with absolute value. This
decision supplies no new IPC formula, number, package family or standards default.
The IPC selector supplies an explicit zero paste ratio: its existing structured
basis has a reduction value, not a ratio. Never borrow a profile ratio for it.

A project-profile selector names a stable UUID and expected canonical object
revision and value hash. Profiles live in an optional UUID-keyed
`process_profiles` collection in native ProjectRoot. Each profile records its
UUID, name, concrete mask/paste policies, explicit paste ratio, declared basis
and provenance. Policies cannot inherit again. Author and select them through
typed, guarded canonical operations with journaled preimages and Undo/Redo;
never through preferences, implicit globals or a private file writer. Preserve
absence on historical ProjectRoot reads. Deletion of a referenced profile must
refuse until explicit dependent selections are reconciled.

Explicit Padstack policies override the selected basis for that process. Absent
raw policy and explicit `Inherit` both request the selected Footprint basis,
while inspection retains their distinct raw presence. No missing selector falls
back automatically to a project profile. No values from unrelated sources mix.
Explicit paste `Aperture` or `ExpansionNm` supplies zero ratio; a ratio is used
only with the selected inherited paste basis or preserved authored placed input.

Missing, ambiguous, stale or unsupported required resolution input is unresolved,
with a source-specific reason. Unknown standards evidence is a separate finding:
explicit geometry can be resolved and usable with unknown standards basis.
Checks disclose that uncertainty; manufacturing never labels it certified.
Unresolved geometry prevents the affected output or new materialization.

<!-- REQ:EFFECTIVE-PROCESS:PROCESS-P02 -->
## Policy and physical layer membership

Mask `Exposed` explicitly uses the copper outline and zero offset; `Tented`
suppresses the opening. Paste `Aperture` explicitly uses the copper outline and
zero offset/ratio; `None` suppresses the opening. Signed `ExpansionNm(e)` offsets
each dimension by twice the declared value. Suppression is an explicit resolved
result, distinct from unresolved geometry or legacy missing authority.

BoardRoot declares front and back exterior copper IDs and, independently for
each face, optional mask and paste layer IDs. Validate copper IDs against the
first and last Copper entries of the declared physical stackup sequence, process
IDs against their actual SolderMask/Paste types, and unique process associations.
A single copper layer may serve both exterior faces; the process associations
still distinguish those faces. Never infer sides from names or numeric distance.

Resolve PadLayer, Through and Blind copper spans through the existing placement
and span authority. For each process, intersect the reached copper span with the
declared exterior faces; enabled apertures occur only on those faces. Through
does not create an aperture when its process policy is suppressed, and no span
creates internal mask or paste. An enabled reached face without the corresponding
declared process association is unresolved. A span reaching no exterior face has
an explicit empty membership for that process.

Reflection and placement-side changes use the existing copper placement transform
to exchange front/back associations, including blind-span endpoints. Source-
preserved explicit placed membership remains authoritative: present empty arrays
mean no openings; missing membership is unresolved rather than empty or all layers.
Retained legacy consumer behavior remains identifiable as legacy, not new native
process authority or certified output.

<!-- REQ:EFFECTIVE-PROCESS:PROCESS-P03 -->
## Exact geometry and adapter limits

Native Padstack circles and rectangles retain their shape and centre. Compute
each dimension independently with checked exact integer/rational arithmetic:

```text
mask:  effective_dimension = copper_dimension + 2 * margin_nm
paste: effective_dimension = copper_dimension * (1 + ratio_ppm / 1000000)
                            + 2 * margin_nm
```

The ppm denominator is the unit conversion, not a tolerance. Native explicit
ExpansionNm has zero ratio. Preserve exact rational dimensions and centres,
including half-nanometre boundaries. Reuse existing exact placement transforms;
never round through float, clamp collapsed geometry, or substitute a bounding
rectangle for unsupported retained shapes. Nonpositive dimensions and overflow
produce explicit source-specific errors before any transaction or artifact write.

Rendering and CAM consume canonical effective geometry and membership. Display
conversion is presentation only. An adapter must represent its supported result
exactly or refuse with a specific unsupported-result error before publishing any
partial output set. Positive delivery includes integer-nanometre circle and
quarter-turn rectangle output on both faces, with nonzero offsets and ratios
whose results are exactly representable. Odd dimensions retain their exact centre.
Nonintegral ratio results and other rotations remain exact query data and require
explicit adapter support or refusal. Refusal does not qualify those manufacturing
cases. PM058 rational-centre and rotated CAM obligations remain open separately.

## Catalog fidelity amendment (qqq9)

The manager ratified this finite extension on 2026-11-21 under the owner's footprint-fidelity grant after independent policy review recorded on qqq9. The existing scalar policies, project profiles, frozen records, and historical journal entries retain their established meanings.

* A native Footprint retains its authored process selector through typed serialization. The absence of a selector remains observable.
* A Padstack may retain an absolute paste margin and a relative per-edge clearance independently. An absent component requires the corresponding value from the explicitly selected footprint process basis. An explicit zero overrides that component. An explicit source layer list excluding paste on a face suppresses that opening. Missing membership authority remains unresolved under P02. With membership present, a fully authored pair resolves without consulting a basis. A partial pair requires an enabled basis and refuses a suppressed basis. Retain the original source bytes and authored fields through acquisition.
* For KiCad 9 per-edge ratios, each axis uses its own copper dimension. Multiply that dimension by the declared ratio, round the source adjustment to the nearest integer nanometre with half values away from zero, then add the signed absolute margin on each edge. Use exact arithmetic. A KiCad ratio inherited from its footprint retains per-edge semantics. Only a native basis ratio uses the whole-dimension equation in P03. Refuse a source aperture requiring KiCad half-size clipping or dimension collapse and preserve the source for review.
* A native rounded-rectangle process aperture carries the effective dimensions and its corner radius. For a source-defined corner ratio, the radius is that ratio times the shorter effective dimension. An exact Gerber flash may use a circle, rectangle, obround, or rounded-rectangle macro according to its geometry. A writer with insufficient precision must report the affected feature before publishing the output set.
* A footprint-local stencil window has its own physical identity, local shape, position, orientation, and declared paste face. It contributes a stencil opening solely on that face. It creates no copper, pin, terminal, or mapping requirement. Independent openings follow placement and reflection and retain their frozen source through save, reopen, Undo and Redo. Stencil coverage is the area of the union of openings intersected with an explicitly identified land, divided by the area of that land. Absent or ambiguous association leaves coverage unknown and preserves the independent openings. Selection of a manufacturing basis and acceptance of a correction remain explicit.
* Preserve source-authored mask-defined lands and segmented exposed-pad stencils. A finding about compliance needs a declared applicable rule and the measured geometry. Neither source import nor an aperture-size comparison certifies the assembly. The DOA2526 corrected land and the DFN stencil-window source in the [catalog audit](../reviews/library-picker-catalog-audit.md) serve as separate proof cases.

### Process openings on polygon lands

The appointed manager ratified the bounded qqq9 polygon rule on 2026-11-21 following independent review. A named undrilled surface terminal may retain a single filled, simple, zero-stroke polygon whose copper contains its entire circular anchor. Check the centre and every edge against the open anchor disk. Preserve the source pad identity, anchor and boundary separately. A suppressed opening contributes no aperture. With zero offset and zero relative resizing, use the exact land contour on its specified face. Refuse other offsets and scaling until the resulting occupied contour can be certified.

### KiCad corner ratios finer than whole ppm

The appointed manager ratified this source-specific rule on 2026-11-21 after independent policy review recorded on qqq9. Retain the exact decimal ratio, both source dimensions and the physical copper radius. Each dimension must be positive, integral and at most 2,147,483,637 nm on the verified KiCad 9 source grid. The ratio must lie in [0, 0.5] and require finer than whole-ppm precision. Reject contradictory corner authorities.

Multiply the exact decimal by the shorter dimension. Accept its nearest integer nanometre only if its distance from the nearest half-integer exceeds (shorter dimension + 1) / 2^50 nm. This condition certifies agreement with source decimal-to-binary64 parsing and multiplication. Refuse ambiguous boundaries, clipping, arithmetic overflow and corners that exceed the physical half-side. For each enabled mask or paste opening, validate both resized axes and repeat the calculation with the retained decimal. Suppressed apertures stay absent. Native whole-ppm records retain exact rational radii and independent stencil windows retain their own dimensions and faces.

### Source geometry for rectangular mask offsets and copper-free openings

Under the qqq9 source-fidelity grant, a library Padstack may explicitly identify its mask geometry as an offset of rectangular copper. Resolve the mask policy and its selected inheritance first. A positive margin expands each dimension by twice the margin and gives the mask corners a radius equal to that margin. A zero or negative margin retains sharp corners. A tented mask has no opening. Reject the selector on other copper shapes. A rectangle without this selector continues to use P03. Source-rounded copper retains its source radius ratio on the resulting dimensions.

A copper-free footprint opening retains its authored dimensions on each declared mask or paste face. A source with both memberships contributes an opening to each medium at the same local position. Keep its identity through placement, reflection and history. Copper-derived land margins do not resize this independent feature. Process inspection, rendering and manufacturing must preserve the resolved radius and layer identity.

<!-- REQ:EFFECTIVE-PROCESS:PROCESS-P04 -->
## Frozen placements, staleness and reviewed updates

Explicit canonical materialization freezes effective geometry, membership, raw
policy presence/values, chosen basis/profile identity, complete library/profile
and stackup pins, resolver version and transform basis. Placed consumers use that
snapshot, not current library values resolved during a read. Profile and stackup
pins participate in current/stale status as library pins do.

Library, profile or relevant stackup changes expose stale placements, their frozen
result, the proposed current result and exact differences. A process-changing
placed update requires a reviewable prepared proposal. Manual users can prepare,
inspect, reject and apply it through the same deterministic operations as agents.
Editing the library alone never changes placed geometry or approves propagation.

Apply validates model/project revisions, placement preimages, source/profile/
stackup pins and complete PM057 correspondence before staging. Preserve placed
Pad IDs only through validated correspondence, never names, coordinates or guessed
identity. Record allocations, retirements and old/new bindings. Reject incomplete
or stale batches atomically. Undo/Redo/replay restore recorded frozen process data
and identities without consulting newer policy to recompute historical geometry.

### Explicit sizing of placed pads with inherited process rules

The designer may select a named process rule for a reviewed set of placed pads
whose exact footprint has no sizing selector. Record the declared basis, concrete
sizing inputs, exact source pins and the affected placed identities in the
project. Apply it only to the inherited components of those placements. Footprint
selectors and explicit padstack overrides retain their authority. This operation
leaves the acquired library revisions intact. Library inspection and subsequent
placements continue to reflect their own sources and explicit selections.

For historical SMDs with missing face information, the retained KiCad source may
supply membership when its digest, provenance, footprint, individual land and
padstack geometry match the pinned native records. Ambiguous or missing evidence
leaves the affected pad unresolved. A single copper layer cannot identify a
physical face by itself. Review the board layer associations and any separate
forward-only capability adoption before applying the undoable opening updates.
Freeze the accepted rule, face evidence, geometry and membership so reopening
or replaying the board reproduces the accepted openings.

IPC-7525C describes stencil design for paste and distinguishes land and
component types. Solder-mask design uses the applicable board fabrication
requirements, registration capability and design rules. Display the declared
basis accurately. Establishing conformity requires applicable rule evidence and
measurements. The PCB layer pattern conveys geometry and carries no compliance
claim. [IPC-7525C scope and contents](https://www.electronics.org/TOC/IPC-7525C_TOC.pdf)

<!-- REQ:EFFECTIVE-PROCESS:PROCESS-P05 -->
## Capability adoption and compatibility

Introduce a separately declared BoardRoot process-source capability for typed
face associations and new frozen process snapshots. Adoption is an explicit
guarded journaled transaction with the actual byte preimage; it is not a change
to historical profile-4 `AdoptBoardSourceProfile` semantics. Existing profile and
operation replay retain their historical meanings.

For PCB display, an unfrozen placed pad may resolve inherited sizing from
the board’s stored pad expansion settings and authenticated footprint layer
membership. Explicit land policies and saved placement openings retain
precedence. Read the declared values, including zero, without filling missing
inputs or assigning global manufacturing defaults. This display projection
requires no format adoption and produces no journal or library writes. Reviewed
placement changes and manufacturing outputs retain their existing authority.

Use a versioned process snapshot nested in the existing binding, omitted when
historically absent. New validation has explicit legacy and process-capable
branches. No read-time defaults, rewrite, implicit adoption or synthetic process
snapshot is permitted. Explicit suppression, resolved geometry and absence of
process authority remain distinguishable. Adoption itself supplies neither
geometry nor permission to apply a placed update. Do not claim that process Undo
reverses forward-only profile adoption. Reject unsupported declared versions.
The new capability adoption is also forward-only: Undo or replay of an inverse
adoption refuses without changing authored state or journal. Replay of its actual
forward entry validates the recorded preimage and restores its exact declared
capability and associations. Ordinary later profile, association and process
materialization edits retain their canonical Undo/Redo. Such edits must preserve
the capability and validate all dependent snapshots; an incompatible edit or
history application refuses atomically rather than downgrading or orphaning them.

Preserve source-resolved imported inputs without reopening import conversion.
No dependency/license/source adoption, HUMAN assessment, GUI visual ratification,
standards certification or fabricated manufacturing threshold follows from PM061.

<!-- REQ:EFFECTIVE-PROCESS:PROCESS-P06 -->
### Project fabrication settings (2026-12-01)

Project Preferences exposes the board's physical mask margin, paste margin,
relative paste adjustment and stencil thickness under the Project Preferences
specification §8. A scoped canonical operation records the settings together,
checks its preimage and supports Undo and Redo. New boards seed the owner-selected
values for ordinary copper-defined SMT lands. The foil thickness is an input to
manufacturing checks. An edit to thickness alone cannot resize an opening.
Existing explicit process authority and saved placement geometry retain precedence.
Use a same-face mask-web warning and evaluate actual stencil apertures before
claiming qualification against any selected process.

## Complete delivery and acceptance

The finite delivery contract covers native manual authoring and basis selection;
effective inspection; explicit frozen placed materialization; process rendering;
mask/paste export with independently parsed exact geometry comparison; library/
profile edits and stale evidence; reviewed update rejection/application; and
Undo/Redo/replay/reopen with canonical identity and journal integrity.

Positive ordinary proof covers both faces, circles and rectangles, positive and
negative process offsets, an explicit nonzero paste ratio, suppression, membership
and odd dimensions. Meaningful negative controls cover missing inherited basis,
ambiguous roles, stale proposals, incomplete correspondence, unsupported exact
consumer geometry, overflow and collapse without authored/journal/artifact loss.
Retain old-profile and source-preserved compatibility proof and distinct review.
Metadata-only inspection, a safe refusal or an isolated fixture does not replace
required positive rendering and manufacturing behavior. Qualification claims must
name actual supported cases and retained gaps; no full manufacturing PASS follows
from this bounded feature.

## Evidence and implementation ownership

Existing complete foundation and parametric route reviews are reused only at exact
unchanged artifact pins verified against `2c34dac0195688dc686f372dce5de29ed2971a67`.
Current source establishes the missing persistence and consumer seams; it does not
establish standards authority. New policy and consumer changes require distinct
review and deliberate same-change route reconciliation.

Owners are shared engine process resolution, canonical project-profile authoring,
BoardRoot capability adoption, component Pad materialization/persistence/projection,
existing library/proposal CLI workflows, GUI protocol/render adapters and engine
process export. The manager owns policy, task synchronization and actual independent
receipt acceptance. One serial guarded proof batch owns each necessary build.

## Execution contract markers

<!-- REQ:EFFECTIVE-PADSTACK-PROCESS:PROCESS-POLICY -->
Record the delegated disposition and independent policy review before execution.

<!-- REQ:EFFECTIVE-PADSTACK-PROCESS:PROCESS-EXECUTE -->
Implement the complete P01-P06 ordinary workflow and safety requirements.

<!-- REQ:EFFECTIVE-PADSTACK-PROCESS:PROCESS-REVIEW -->
Obtain distinct actual source and ordinary-behavior review of that full contract.

<!-- REQ:EFFECTIVE-PADSTACK-PROCESS:PROCESS-LAND -->
Record actual manager acceptance, source-pinned availability, landing and closure.
