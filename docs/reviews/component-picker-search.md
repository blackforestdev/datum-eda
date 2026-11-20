# Responsive, complete component search

Task `dat-picker-search-responsive-complete-uwpv` follows the owner's report of
four-second searches, misleading totals, and `r` returning only one resistor.
The bounded change preserves the existing shared native form and canonical
configuration, review and placement handlers.

The installed 97,405-head catalog contains 97 supported Symbol matches for
`resistor`, including `R`, `R_Small`, `R_Small_US` and `R_US`. The reported 29
matches could not be reproduced for that exact catalog query. The former GUI
count represented only loaded rows. For `r`, the first mixed SQL batch contained
one supported `R` and 31 unavailable records which the GUI then hid. Availability
now filters before ranking and pagination. A window count reports the complete
filtered total while continuous scrolling loads bounded pages. Case-insensitive
substring search across indexed metadata remains the matching rule; exact names
rank first without suppressing other matches.

Repeated full-catalog integrity verification was the principal avoidable search
cost. Each engine session now owns one read-only search connection. Verification
credit applies only to its unchanged SQLite snapshot, generation, data_version,
and database/WAL file witnesses. Replacement reopens without inherited credit;
changes during the pinned transaction refuse the result. Failed verification
never earns credit. New/changed sources still undergo full verification. Selected
asset resolution and canonical writes retain their existing checks. There is no
new dependency, background index builder or whole-catalog in-memory preload.

## Verification

Local raw proof is under `.datum/scratch/picker-search-responsive/`.
`candidate-sources.json` pins the 17 Rust files; `build-result.json` pins the
matching GUI, CLI and daemon binaries. The guarded release trio build passed
with zero Rust compiler warnings. Five reader safety tests and six protocol tests
passed. Reader negatives cover same-generation projection corruption, WAL/stale
generation, file replacement and replacement between connection selection and
snapshot. Paging checks include supported-only filtering, compatibility default,
full counts, final pages and an out-of-range offset. Source health passed for
4,211 files and the unchanged evidence route passed for 30 routes/133 artifacts.

Ordinary native GUI input ran against the installed catalog and a new disposable
project in an isolated owned Weston envelope, with native Wayland/Vulkan and the
installed llvmpipe CPU adapter. The owner's display and `QA_TEST_02` were not used.
The visible progressive queries returned:

| Query | Supported matches | Request to publication | Next settled form presentation |
| --- | ---: | ---: | ---: |
| `r` | 16,787 | 238 ms | 257 ms |
| `res` | 596 | 227 ms | 249 ms |
| `resistor` | 97 | 183 ms | 201 ms |

`search-timing.json` derives these from matching query/session diagnostics and the
following actual native Form presentation ledger. They describe this isolated
run after initial source verification, not physical display latency or a
statistical performance guarantee. Capture/controller waiting is excluded.

Continuous wheel scrolling loaded 32 + 32 + 32 + 1 resistor rows and reached the
last result without page buttons. `R_Small` exposed both European and US small
variants. Keyboard navigation toggled unavailable records on (`r`: 21,843 total)
and off (16,787), with correct query/session reset and supported rows retained.
Named captures retain the observed result and configuration states.

The workflow selected `R_Small_US`, entered `4k7`, chose `R_0603_1608Metric`,
explicitly mapped pad 1 to pin 1 and pad 2 to pin 2, and confirmed the mapping.
Symbol-review Cancel returned the complete draft and left all 28 then-saved
non-runtime JSON files unchanged. Title movement and corner resizing retained
the draft. Existing canonical format, footprint and Symbol reviews were used;
ordinary input then placed `R1`, saved and cold reopened the project. Public resolver
queries and persisted Part, Footprint and mapping records agree with the choices.
All 41 saved design/library/revision JSON files remained unchanged across reopen;
terminal runtime context files are excluded. All owned GUI, daemon, compositor,
input and bus processes stopped, and the owned runtime directory was removed.

## Scope and retained limits

Previous host and component workflow proof retains its original candidate in
`component-picker-owned-host.md` and `component-picker-scroll-and-footprint.md`.
This change does not expand converter coverage or claim whole-library, PCB,
manufacturing, physical desktop or accessibility qualification. The existing
Component AT-SPI gap remains separate intake `dat-component-form-accessibility-pp0z`;
converter gaps remain `dat-resistor-footprint-coverage-rh7j`.

Failed initial test compilation, guarded cache refusals, and a wrong CLI package
name are retained in raw logs. Only explicitly released, rebuildable compiler
outputs were retired with existing tools while no compiler was active; the
40 GiB cap and accepted evidence were preserved. The engine test target retains
an unrelated unused-variable warning in `library_assets/closure_tests.rs`; the
final release build has no Rust compiler warnings.

An optional additional `R_US` capture after cold reopen used stale absolute
coordinates after the compositor moved Main. Its publication wait timed out;
the controller cleaned up in `finally`. No PASS is claimed for that extra drive.
The completed progressive search, all-97 scrolling, small-variant configuration,
Cancel, movement/resize, placement and cold-persistence evidence precede it and
remain valid. `R_US` presence is independently established in the real catalog
and the retained prior workflow proof.

## Independent review

Reviewer thread `01a1f764-5009-7e70-8e86-f276c7a403b6`
(`/root/picker_authority`) returned bounded independent PASS with no blocker.
Implementer/manager thread is `01a1ed29-fac2-7ff1-be9a-524032737844`.
The review covered the unchanged 17-file source candidate, matching release trio,
focused tests, observed search/count/timing and availability behavior, retained
configuration/Cancel, placement/cold persistence, cleanup and stated limits.
The shared process environment reports the parent's session ID; reviewer
distinctness is established by the actual separate reviewer thread above.

Reviewed source-pin manifest SHA-256:
`e7ff9797b48a009ff7235ec8c7bb15d21ab9a0804b603837b18aca850c754357`.
Reviewed binary hashes:

- `datum-gui`: `54507c3f3d7a443443b52b5f284deb690d85f3ece775ec07321675276f932a0e`
- `datum-eda`: `5c2ea7e39f13ae3da55f3f8612b949c6552168b89e289ea135a80ea7c92eba7a`
- `eda-engine-daemon`: `b1ae3420331e601b4f67aa4f0d35f637f8c2c8f2d4f32687bc59ba70183f76cc`
