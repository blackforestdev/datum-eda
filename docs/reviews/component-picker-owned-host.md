# Component selection in the shared native form host

Task `dat-picker-owned-host-8sw0` follows the owner’s request to restore ordinary
window movement and edge/corner resizing without losing the delivered component
selection workflow. The existing library-surface content and semantic handlers
remain responsible for search, previews, source review, Value/Footprint
configuration, cancellation and canonical placement.

The shared native form slot selects New Project, Open Project or Component by
class. Component and its nested configuration/footprint steps use the existing
owned-dialog surface, native parent policy, frame coordinator and GPU recovery
lifecycle. Preferences use that same surface implementation. The compositor owns
title-bar movement and edge/corner resizing. Component content uses the actual
client extent and preserves the normal/narrow composition and fixed footer.
The duplicate editor-painted component overlay is removed.

Dialog-local cursor and published geometry remain separate from Main. Keyboard
navigation, continuous SQL continuation and list/preview scrolling use the
component window’s presented geometry. Session-bound pointer release, shared text
drag selection and retiring Escape ownership protect existing input behavior.
Captured placement context and canonical mutation authority are unchanged.

## Verification

Machine-local evidence is retained under `.datum/scratch/picker-owned-host/`:
`candidate-sources.json`, `build-result.json`, `product-verification.json`,
`persisted-choices.json`, raw build/test logs and named GUI captures.
The final guarded release GUI build passed with zero Rust compiler warnings.
Three focused picker renderer regressions passed. Source-health (4,209 files),
Cargo resource policy and the unchanged evidence route (30 routes / 133 artifacts)
passed. Independent source and product reviews passed for this bounded candidate;
`source-review.json` and `final-review.json` retain their scope and findings.

Ordinary native Wayland/Vulkan input ran in an owned desktop-shell Weston envelope
with pixman compositor capture and the installed llvmpipe CPU adapter. Captures and
native presentation telemetry establish title movement, right/left and bottom
resizing, both lower corners, and normal/narrow reflow. Verified client extents
were 900×700, 1000×700, 1100×700, 1100×770, 1160×710, 960×600 and 560×600.
The query and selected preview survived these transitions. Continuous results
extended 32 → 64 → 96 without page buttons. Reverse mouse drag replaced the search
text correctly, and the configuration preview scrolled independently of results.

The owner-visible workflow selected `R_US`, entered `10k`, chose
`R_0805_2012Metric`, explicitly mapped pad 1 to pin 1 and pad 2 to pin 2, and
confirmed the mapping. Footprint-chooser Cancel retained the value and search;
all five initial design files and the writer lock were unchanged before adoption.
Project-format, footprint and Symbol reviews used their existing canonical paths.
Symbol-review Cancel retained the complete draft. After adoption, ordinary input
placed `R1`, saved, and cold reopened it. Public resolver queries and the persisted
Part/Footprint/map records agree with the visible choices. All 41 saved design,
library and revision JSON files were unchanged across cold reopen. Terminal runtime
context files were excluded from that design-persistence comparison and changed
as expected for the new session.

New Project and Open Project opened and canceled through the same form host;
New Project accepted text. Global Preferences opened and filtered its search.
This is a bounded dialog smoke check, not complete qualification of those features.
All owned GUI, daemon, compositor, private input and bus processes were stopped;
owned runtime cleanup is recorded. The owner's display and `QA_TEST_02` were not used.

## Retained limits and failed attempts

Two initial capture attempts failed helper assumptions: Component has no separate
AT-SPI dialog node, and native decoration grabs can blur the client. Those attempts
are retained in `gui-atspi-readiness-failed/`, `gui-focus-after-title-failed/` and
their input runner logs. The completed diagnostic captures bind actual settled
native-host presentation and stable compositor pixels. Decoration-grab captures
make no keyboard-focus or AT-SPI identity claim. Baseline and candidate accessibility projections expose New/Open/Preferences,
without a Component branch; no loss of existing picker accessibility was found.
Accessibility qualification and physical desktop/compositor qualification are not
established here.

Early renderer runs exposed stale unconfigured-Symbol placement expectations and
extent-dependent scroll/ellipsis assumptions. The final tests retain eligibility,
control reachability, per-label width, clipping, continuous-result and independent
preview checks; independent review confirmed the corrections. Failed runs remain
in `picker-tests.log` and `picker-tests-2.log`. One extracted-module import error
and guarded cache-cap refusals remain in raw build logs. Only explicitly released,
rebuildable compiler outputs were retired through existing retention tools; the
40 GiB hard cap, current release trio and accepted QA evidence were preserved.
A parallel public resolver query encountered the writer lock; serialized queries
then succeeded.

The earlier two-resistor proof in `component-picker-scroll-and-footprint.md`
retains its original candidate and scope. This task does not extend library
conversion coverage or establish whole-library, PCB or manufacturing qualification.
