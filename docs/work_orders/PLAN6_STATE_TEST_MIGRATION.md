# Plan 6, task 1: state library and test migration

Status: accepted after independent review and local preview verification, 2026-10-02.
Parent: [6. Finish and prove](../MILESTONE_6_FINISH.md), ordered task 1.
Starting revision: `4a158c4`, clean `master`, verified 2026-10-02.

## Assignment and ownership

Mode: implementation. Astra owns scope, independent review, plans/TODO,
publisher and commit. The single `planet_trader_luna` worker, configured as
`gpt-6-luna`/`xhigh`, owns only the files below. No nested delegation, concurrent
source edits, worker commits or publishing. Other project work must be preserved.

Goal: run the 27 existing state regressions through the production library API,
with one state implementation shared by the binary and integration tests. This
continues the remaining migration dependency before expanded gameplay tests.

Worker-owned files:

- `src/lib.rs`: expose `pub mod state;` and update its purpose comment.
- `src/main.rs`: replace binary `mod state;` with the library import alongside
  data; preserve all runtime/capture setup.
- `src/state.rs`: remove its legacy test wiring and make `Planet::from_type`
  an intentional documented public constructor. The constructor is already
  used by production generation; preserve its randomness, pricing and body.
  Keep all other state/save rules identical.
- `src/state/terraforming.rs`: remove the unused `apply_tool` forwarding method
  and its `allow(dead_code)`; add the missing module-purpose comment. Keep
  `apply_tool_with_intensity` and every calculation unchanged.
- `src/state/tests.rs`: remove after all 27 cases and its fixture are migrated.
- `tests/state_acquisition.rs`, `tests/state_intervention.rs`,
  `tests/state_guards.rs`, `tests/state_market.rs`,
  `tests/state_persistence.rs`, `tests/state_research.rs`: migrated cases only.
- `tests/support/state_data.rs`: the existing `test_data` fixture with imports
  adapted to the library and visibility sufficient for these test modules.

Use normal Rust test-module wiring entirely under `tests/` (a named helper file,
no new `mod.rs`). Do not include production source directly, add source test
hooks, duplicate state modules, dependencies, manifests or workspace changes.
No asset, data validator, UI, capture, progression, persistence behavior or
balance changes. Report necessary scope expansion before editing other files.

## Preservation and case mapping

Keep every existing test name, input and assertion. The only test-body change
is replacing calls to `apply_tool(&tool)` with
`apply_tool_with_intensity(&tool, ToolIntensity::Standard)`. Import and formatting
changes are expected. The constructor visibility avoids changing the existing
not-started-session fixture. The minimal `test_data` fixture intentionally does
not represent a complete embedded catalogue; do not add validation to session
construction or change the fixture to satisfy the new embedded-data validator.

| Suite | Existing cases |
| --- | --- |
| acquisition (5) | purchase/selection; reputation contract counts; modal start/close; unaffordable preservation; distinct scan names |
| intervention (4) | primary/side effects; biosphere and persistence; intensity; forecast precision |
| guards (4) | no active planet; locked tool; low credits; actions before session start |
| market (5) | authored prices; compatibility pricing; eligible sale; rejected sale preservation; salvage |
| persistence (4) | round-trip; research canonicalization; legacy investment; legacy save shape |
| research (5) | matching unlock; points/repeat guard; knowledge discovery; spending/prerequisites; complete catalogue unlocks |

The six suites organize distinct existing responsibilities with at most five
cases each. Preserve all useful regressions; do not add tests or collapse
assertions just to change the count. Public seams must serve the actual binary
and tests; private state internals stay private.

## Acceptance and verification

- All 27 state cases move out of `src/`, each discovered exactly once. Existing
  data/validation and other legacy suites remain untouched. Full result remains
  52 passing tests: 16 binary and 36 integration, with 0 library/doc cases.
- Source ownership changes are limited to the library seam, public constructor,
  removal of legacy wiring/wrapper and purpose comments. Gameplay, save output,
  RNG order and rendering are unchanged.
- Every Rust file remains at most 800 physical lines, new/touched functions at
  most 100 lines, with the empty source-size exception list retained.
- In the actual checkout run `cargo fmt --check` (normal `cargo fmt` if needed),
  `..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings`, and
  `..\rust_management\cargo.ps1 test`. The full run covers all migrated targets;
  a duplicate focused run is unnecessary if this succeeds. Wait for commands
  to finish; report actual failures without alternate manifests/source copies.
- Astra compares all moved test bodies/fixture against `4a158c4`, reviews the
  actual production diff and completed command outputs, then runs the required
  no-argument publisher to the authorized local preview. No UI captures or
  human-playtest evidence is required for this ownership-only change.

Return a concise completion report immediately after checks: changed files,
actual exit codes and suite counts/output excerpts, final file/function sizes,
any unresolved issue and requested versus observed model/effort metadata.
Do not edit documentation/status, publish, commit or begin another slice.

## Accepted evidence

Independent comparison against `4a158c4` found all 27 test bodies and the shared
fixture unchanged apart from formatting, imports/fixture visibility and the
six explicit Standard-intensity calls. The six suite counts are 5, 4, 4, 5,
4 and 5 as mapped above. Each original name is present once.

The production diff contains only the library ownership/import change,
documented constructor visibility, purpose comments and removal of legacy test
wiring/the unused forwarding method. Constructor, gameplay, progression and
save bodies are unchanged. The lead caught and requested correction of a
remaining binary module declaration and private fixture; the first full test
run then caught a missing `compatibility` import. All were corrected.

The final worker checks in the actual checkout exited 0: `cargo fmt --check`,
shared-wrapper Clippy with `--all-targets`/`-D warnings`, and the full test run.
All 52 tests pass: 16 binary, 36 integration, 0 library/doc tests, including the
unchanged source-size and asset gates. No test is removed or ignored. The lead
reviewed the results, final actual diff, complete case/fixture comparison and
file/function counts. The largest project Rust file remains 710 lines; the
largest migrated suite is 147 lines, and all migrated functions are below 100.

The lead's no-argument `publish.ps1` exited 0 after building and packaging both
Windows and WebGL releases and deploying to
`\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`.
No new UI capture, browser/touch interaction or human playtest is claimed.
Manifests, locks, data, validation, progression and other legacy suites are
unchanged. Five source suites remain for the next migration slice.

The user also approved the future research-disclosure policy during this slice;
the lead recorded it in Plans 3/5 and the index. It changes no runtime behavior
here. The configured worker requested `gpt-6-luna`/`xhigh`; the delegation tools
exposed no independent runtime model/effort metadata.
