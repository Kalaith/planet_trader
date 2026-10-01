# Plan 6, task 1: migrate the data tests through a library API

Status: implemented and accepted on 2026-10-02; this data slice only.
Parent: [6. Finish and prove](../MILESTONE_6_FINISH.md), ordered task 1.
This is a slice of that task, not a new milestone or completion of Plan 6.

## Assignment and boundary

Astra leads; one `gpt-6-luna` worker at `xhigh` implements only when explicitly
assigned implementation. Setup/read-only review of this document permits source
inspection and a scope/risk report only: no migration, builds, tests, commits,
pushes, installations, publishing, or deployments.

Goal: make the existing data API a real library dependency of the game and move
its two existing regression tests out of `src/`, with no behavior changes.
This is the smallest safe starting slice because `data.rs` depends on toolkit
loading, Serde and standard collections, not on the game/state/UI modules. Its
tested `GameData::load` and `slugify` API is already public within that module.
The one-test UI suites would require exposing private UI seams; the market
label suite tests obsolete test-only code and offers no useful library foothold.

## Source inventory inspected on 2026-10-01

Source HEAD at planning baseline: `b3d4aa7`; README/TODO edits and the seven
milestone planning documents already existed uncommitted. Reinspect the actual
checkout when starting. Counts below are static `#[test]` declarations, not
executed test results.

| Existing source suite | Tests | Coverage to retain across the overall migration |
| --- | ---: | --- |
| `src/data/tests.rs` | 2 | Embedded content/defaults and stable tool IDs; this slice |
| `src/artwork/tests.rs` | 2 | Six species portrait mappings and research atlas coverage |
| `src/game/tests.rs` | 9 | Capture seed scenes/aliases, gallery and market refresh conditions |
| `src/state/tests.rs` | 27 | Purchase/guards, tool effects and bounds, market/salvage, save/migration, research/knowledge, intensity/forecast and distinct scan names |
| `src/ui/tests.rs` | 1 | Wheel scroll direction |
| `src/ui/market/tests.rs` | 1 | Obsolete test-only refresh label; evaluate removal in its later slice |
| `src/ui/planet_graphics/tests.rs` | 3 | Legacy visual RNG streams, six biomes and deterministic environment-sensitive seed |

There are 45 source test declarations plus the existing asset-registry and
source-size integration tests. Leave the other six source suites untouched in
this slice, including state fixtures and their `apply_tool` calls. Later work
must deliberately replace that wrapper with `apply_tool_with_intensity` and
handle the obsolete label. Do not mark the overall seven-suite migration done.

## Design settled by Astra

1. Add a real `src/lib.rs` with a module-purpose comment and `pub mod data;`.
   Expose the existing cohesive data module only; keep its private constants,
   defaults and color helper private. Do not export game/state/UI/artwork yet.
2. Replace `mod data;` in `src/main.rs` with `use planet_trader::data;`. The
   binary's remaining modules continue using `crate::data` through that import.
   There must be one compiled data-module definition shared with integration
   tests, not duplicate source inclusion. Keep the game loop/window/capture
   entry point and the other binary module declarations unchanged.
3. Move `src/data/tests.rs` to `tests/data_loading.rs`; replace `use super::*;`
   with explicit `use planet_trader::data::{GameData, slugify};` (let rustfmt
   order imports). Remove only the data module's trailing test declaration.
   Retain both test names, inputs and every assertion. No new tests are needed.
4. Cargo auto-discovers `src/lib.rs`; keep `Cargo.toml`, both lockfiles, workspace
   configuration and dependencies unchanged. This is an intentional production
   API used by `main.rs`, not a placeholder crate or test-only source inclusion.

Worker-owned file allowlist:

- `src/lib.rs` (new).
- `src/main.rs` (data import only).
- `src/data.rs` (remove its `#[cfg(test)] mod tests;` only).
- `src/data/tests.rs` (move out).
- `tests/data_loading.rs` (moved suite and import).

No asset/JSON changes, semantic validation, ID algorithm changes, save handling,
UI/rendering changes, action/capture extraction, visibility expansion in other
modules, dependency upgrades, new features, or broad formatting. Stop and return
the reason to Astra if an error requires files or design outside this boundary.
Leave README/TODO/plan edits to Astra after acceptance, preserving prior work.

## Behavior and acceptance

- `GameData::load` still uses toolkit labeled embedded JSON loading and the same
  paths. Preserve Serde field names/defaults, error labels, blank-color fallback,
  and blank-tool-ID fallback. No content, configuration or algorithm changes.
- Preserve `embedded_planet_trader_data_loads`: game name `planet_trader`, 15
  planet types, 16 tools, 6 species templates, 15 planet names, 13 research nodes,
  authored species biosphere bounds, nonempty colors and nonempty tool IDs.
- Preserve `tool_names_receive_stable_ids`: `Ice Comet Bombardment` produces
  `ice-comet-bombardment`; `Cryo-Atmos Converter` produces `cryo-atmos-converter`.
- Both tests run once through `planet_trader::data` in `data_loading`; they are
  no longer compiled as binary unit tests. The six remaining suites and the
  existing asset/source-size gates still run. Static expectation: 43 remaining
  source cases + 2 migrated cases + 2 existing integration cases, no deleted,
  ignored or duplicated coverage. Verify the test runner's actual listing.
- Keep every `.rs` file at or below 800 physical lines and the source-size
  exception list empty. No `#[path]`/`include!` test workaround, copied source,
  disabled tests or warning suppressions to force a pass.
- Astra independently compares the moved assertions and checks that runtime
  code differs only in data-module ownership/imports. Builds/checks must use
  the actual checkout and real workspace, with truthful blockers.

## Validation procedure

Before edits, use the shared wrapper to capture the actual baseline test list
and results in command output. Record pre-existing failures without fixing
unrelated projects. After edits, use focused and complete verification:

```powershell
..\rust_management\cargo.ps1 test '--' --list
..\rust_management\cargo.ps1 test
# After migration:
cargo fmt --check
..\rust_management\cargo.ps1 test --test data_loading
..\rust_management\cargo.ps1 test '--' --list
..\rust_management\cargo.ps1 clippy '--' -D warnings
..\rust_management\cargo.ps1 test
```

The final full test run includes `tests/code_standards.rs`; run the standalone
gate only if needed for diagnosis. Never create temporary/alternate projects,
manifests, logs or captures to manufacture evidence. If the real workspace is
blocked, report the offending path and leave validation open.

Astra owns required final repository checks and the no-argument `publish.ps1`
step during an authorized implementation task, after reviewing the actual
publisher destination. Respect any current user restriction; record a blocked
publish instead of bypassing it. No publisher runs during setup or this work
order's read-only handoff. No new UI captures are required by this source/test
placement slice; do not claim fresh browser or visual verification.

Worker handback: exact changed files/diff summary, preserved assertion mapping,
test discovery counts, actual commands/results, evidence, limitations/questions,
and model/effort metadata if exposed. Astra reviews independently, sends any
bounded corrections to the same worker, and accepts only this data slice on
evidence. Remaining Plan 6 tasks and TODO entries stay outstanding.

## Accepted implementation evidence — 2026-10-02

Implemented in `D:\WebHatchery\RustGames\planet_trader` on `master`, starting
from source HEAD `b3d4aa7`. Existing README/TODO, milestone plans and agent setup
were preserved for the repository-required all-project commit. The worker
changed only the five allowlisted paths. The lead owns these acceptance notes.

Independent diff review found no defects. Excluding the import line, the moved
test file matches the original exactly: both names, all inputs, six content
counts/name checks, biosphere bounds, color/ID checks and both slug assertions
are retained. `src/data.rs` differs only by removal of its trailing test wiring.
`main.rs` imports the library module; `lib.rs` has a purpose comment and only
`pub mod data;`. No duplicate source inclusion or public helper expansion was
introduced. Manifests, dependencies, both lockfiles, workspace configuration,
assets, the other six source suites and existing integration gates are unchanged.

The completed commands below ran in the actual checkout with exit code 0:

| Stage | Command | Result |
| --- | --- | --- |
| Baseline | `..\rust_management\cargo.ps1 test '--' --list` | 45 binary cases + 2 integration cases |
| Baseline | `..\rust_management\cargo.ps1 test` | 47 passed |
| Migrated | `cargo fmt --check` | Passed |
| Migrated | `..\rust_management\cargo.ps1 test --test data_loading` | 2 passed |
| Migrated | `..\rust_management\cargo.ps1 test '--' --list` | 43 binary + 2 data + 2 existing integration cases; library/doc tests 0 |
| Migrated | `..\rust_management\cargo.ps1 clippy '--' -D warnings` | Passed |
| Migrated | `..\rust_management\cargo.ps1 test` | 47 passed, including the unchanged source-size and asset gates |
| Lead review | `..\rust_management\cargo.ps1 test` | Independently observed all 47 passing, with no ignored or filtered cases |
| Lead | `.\publish.ps1` | Windows/WebGL build, packaging and local preview deployment passed |

The first formatting check found import order and trailing whitespace to fix;
`cargo fmt` corrected them and the final check passed. An initial post-migration
listing attempt returned a build-wait message without a captured exit status;
the retry completed successfully. The worker found no remaining test-wrapper
process. The lead's completed full run independently confirmed discovery and
execution of all 47 cases.

Both migrated tests are discovered once in `data_loading` and no longer appear
among binary unit tests. No tests were ignored or deleted. The largest Rust
file is 710 physical lines; the source-size exception list remains empty.
The lead also checked whitespace and compared the original/moved test bodies
and unchanged production data code directly.

The publisher targeted
`\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`. No UI changes,
new captures, live browser/touch checks or native game launches were part of
this slice. Broader runtime acceptance remains in Plan 6.

Requested worker: `planet_trader_luna`, configured as `gpt-6-luna` with `xhigh`
effort. Spawn/list tools exposed names and status, without independent runtime
model/effort selection. Runtime selection therefore remains unverified.
Only this data slice is accepted; the six remaining source suites and all
other milestone tasks remain open.
