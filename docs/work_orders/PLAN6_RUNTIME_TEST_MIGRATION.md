# Plan 6, task 1: complete the runtime test migration

Status: accepted after independent review and local preview verification, 2026-10-02.
Parent: [6. Finish and prove](../MILESTONE_6_FINISH.md), ordered task 1.
Starting revision: `78bf5dc`, clean `master`, verified 2026-10-02.

## Assignment and ownership

Mode: implementation. Astra owns scope, independent review, documentation,
publishing and commits. The one `planet_trader_luna` worker, configured as
`gpt-6-luna`/`xhigh`, implements only the following boundary. No nested worker,
concurrent source editing, worker publishing/commits or subsequent slice.
Preserve other work in place.

Goal: move the remaining five source suites into integration tests using the
same production library as the binary. Keep rendering, capture presets, RNG,
asset lookup, input and game rules unchanged. Remove the obsolete market-label
test/helper and preserve all useful assertions, completing the test foundation.

Worker-owned files and exact changes:

- `src/lib.rs`: expose the existing `artwork`, `game` and `ui` modules alongside
  data/state, and update the module-purpose comment.
- `src/main.rs`: remove binary module declarations and the now-unused data/state
  imports; import `planet_trader::{game::Game, ui}`. Keep the window/main bodies
  unchanged. No duplicate module/source inclusion.
- `src/artwork.rs`: expose and briefly document the pure `alien_index` and
  `technology_index` mapping functions; rename the shadowing local `name` in
  `alien_index` to `normalized_name`. Preserve matching order and atlas indices.
  Remove source test wiring. Keep drawing and asset loading unchanged.
- `src/game.rs`: publicly re-export `CaptureSceneSeed` and `gallery_planets`
  from their still-private child modules; expose/document `market_refresh_due`.
  Remove source test wiring. No other method/body changes. Existing oversized
  action/capture methods remain in the separately tracked extraction task;
  this ownership change does not expand them.
- `src/game/capture.rs`: expose/document `gallery_planets`; add a purpose comment.
  Preserve its body and the private gallery type helper.
- `src/game/capture_scene.rs`: expose `CaptureSceneSeed`, its existing fields
  and `for_scene`; add purpose/API comments. Preserve constructors and presets.
  The public seed is the plain capture configuration used by the real runtime.
- `src/ui.rs`: expose/document the pure `wheel_scroll_delta`; publicly re-export
  only `BiomeKind`, `VisualRng`, `biome_kind` and `planet_seed` from the private
  planet graphics module. Remove test wiring. Keep renderer/layout bodies and
  all other module visibility unchanged.
- `src/ui/planet_graphics.rs`: expose/document those four deterministic visual
  policy seams and `VisualRng::{new,next_u64,unit,between}`; keep RNG state private.
  Add its purpose comment and remove source test wiring. No changes to biome
  thresholds, seed arithmetic, legacy zero behavior, colors or drawing.
- `src/ui/market_deck.rs`: remove only its test module wiring and the entire
  test-only `market_refresh_label` helper; add its missing purpose comment.
  The helper has no production caller. Keep live rendering unchanged.
- Delete the migrated `src/artwork/tests.rs`, `src/game/tests.rs`,
  `src/ui/tests.rs`, `src/ui/planet_graphics/tests.rs` and the obsolete
  `src/ui/market/tests.rs` after the retained cases are present below.
- Add `tests/artwork_mapping.rs`, `tests/capture_scenes.rs`,
  `tests/market_refresh.rs`, `tests/ui_input.rs` and `tests/planet_visuals.rs`.
  Keep the existing planet test fixture under `tests/planet_visuals.rs`.

These narrow public seams expose actual mapping, input, preset and visual
policies used by production. Private drawing functions and UI submodules stay
private. No test-only production API, source test hooks, alternate source tree,
dependencies/manifests/locks, assets, workspace, save or gameplay changes.
Report required scope expansion before editing other files.

## Test preservation and organization

Keep every retained assertion and input unchanged, adapting only imports,
qualified module paths and formatting. Map the existing tests as follows:

| Target | Cases |
| --- | --- |
| artwork_mapping | Both existing mapping tests (2) |
| capture_scenes | Tutorial, research, biosphere and gallery cases (4); one entry/overlay-preset case described below (1) |
| market_refresh | Existing started-session/tutorial/interval policy test (1) |
| ui_input | Existing wheel-direction test (1) |
| planet_visuals | Existing RNG stream, six biomes and environmental seed cases (3) |

To meet the five-case capture feature target without dropping regressions, keep
the original home, settings, reset and ordinary capture test bodies as four
private helper functions in `tests/capture_scenes.rs` (remove their `#[test]`
attributes). Add one clearly named `#[test]` that calls each helper once. The
four helpers exercise related entry/overlay preset flags; all original aliases
and assertions remain. Do not change their bodies or merge away assertions.

Delete only the obsolete refresh-label test. The 15 useful original binary test
bodies still execute once, organized into 12 integration cases. The full suite
therefore becomes 48 tests: the existing 36 integration cases plus these 12,
with zero source/library/binary/doc tests. No ignored tests or new coverage.

## Acceptance and verification

- All `#[test]`, `#[cfg(test)]`, legacy test wiring and test-only helpers leave
  `src/`. The 15 retained regression bodies and planet fixture are preserved.
  Exactly the obsolete label case is removed; four capture cases are grouped.
- The binary uses the shared library for all game modules. Actual rendering,
  capture seeds, RNG streams, asset mapping and input calculations are unchanged.
  Only the declared public seams and the shadowing-local rename affect source.
- Every Rust file stays within 800 physical lines and new/touched functions
  within 100 lines; keep the source-size exception list empty. Existing untapped
  oversized UI/action methods remain the explicit later audit work.
- Run `cargo fmt --check` (normal `cargo fmt` if needed),
  `..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings`, and
  `..\rust_management\cargo.ps1 test` in this checkout. Full tests provide the
  case discovery evidence; no duplicate focused run is needed if they pass.
  Wait for completed commands and report real failures, never work around the
  actual workspace. Do not create scratch files, logs or source copies.
- Astra compares the actual production diff and every retained body/fixture
  against `78bf5dc`, inspects the completed check results, and runs the required
  no-argument local preview publisher. Verify the same two registered assets
  are packaged. This migration changes no screen, so new UI captures or human
  playtesting are not required and must not be claimed.

Return promptly after checks with changed paths, exact exits and suite counts,
largest file/function sizes, any unresolved issue, and requested versus exposed
model/effort metadata. Stop for review without editing docs/TODO or committing.

## Accepted evidence

The final production diff contains only the declared module ownership/public
seams, purpose/API comments, the artwork local rename, and removal of test
wiring/the obsolete label helper. Renderer and game method bodies, presets,
RNG/seed arithmetic, lookup order and atlas indices are unchanged.

Independent comparison against `78bf5dc` confirms all 15 useful regression
bodies and the planet fixture retain their inputs and assertions after the
declared import/path changes. The four related capture helpers are each called
once by the aggregate case. Exactly 12 integration cases replace the previous
16-case binary suite after removing one obsolete test and grouping four cases
into one. No `#[test]`, `#[cfg(test)]` or test wiring remains under `src/`.

The worker fixed a capture-test generation expression and the lead corrected
the new RNG documentation to describe its zero-state fixed point precisely.
Final actual-checkout commands exited 0: `cargo fmt --check`, shared-wrapper
Clippy with `--all-targets`/`-D warnings`, and full `test`. All 48 integration
tests passed, with zero library/binary/doc tests. The source-size gate remains
unchanged and passes; the largest Rust file is 710 lines and the largest touched
function is 96 lines. The lead reviewed the real diff, case comparisons and
completed results. No dependency, manifest, asset or workspace changes occurred.

The lead's no-argument `publish.ps1` exited 0. Windows and WebGL releases both
packaged the same two registered assets and deployed to the authorized preview:
`\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`.
No new UI captures, browser/touch review, human playtests or external deployment
are claimed. The source-test migration is complete; the separately listed
oversized function and UI/persistence work remains open.

The configured worker requested `gpt-6-luna`/`xhigh`. The delegation tools
exposed no independent runtime model/effort metadata.
