# 6. Finish and prove

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-11** and
cross-cutting code-standards completion. Historical status: shipped in Phase 1;
fresh demo acceptance remains open.

## Outcome, evidence, and gap

A bounded demo survives return sessions and bad storage, remains usable by touch,
and has evidence that players want another different deal. Toolkit persistence,
save migration, captures, CI, publishing wrappers, and a root thumbnail already
exist. [state.rs](../src/state.rs) has round-trip/migration rules; all retained
tests now use the library from `tests/`. `GameData::load` validates embedded data
after toolkit parsing and legacy fallbacks. Startup ignores save-load errors;
permissive legacy fallback and
slot-existence-based Continue need malformed-save investigation. `itch.json`
still points to `owner/game-slug`. The planning pass exercised none of these;
subsequent verification is recorded under accepted slices below.

## Scope and dependencies

Task 1 precedes expanded tests; task 2 precedes changed content. Final acceptance
depends on Plans 1-5. Keep the current browser/Windows architecture, toolkit
persistence and existing publisher. No cloud saves, new launcher, analytics
service, future expansion, or broad dependency upgrade.

## Ordered tasks

1. **Accepted 2026-10-02:** all retained source tests use the shared production
   library from `tests/`; the obsolete refresh label and unused `apply_tool`
   wrapper are removed. The empty-exception source-size gate is preserved.
   Action/capture extraction continues under task 3 before those handlers expand.
2. **Accepted 2026-10-02:** semantic JSON validation after toolkit parsing and
   legacy fallbacks, with five integration cases and repaired research aliases.
   Keep this gate current when later slices move capabilities and rules into
   typed data; see the accepted evidence below.
3. Complete the retained standards audit across touched systems: typed economy
   and text data, shared rule results, functions within the 100-line limit,
   module-purpose comments, and `src/artwork.rs` parameter shadowing. Keep every
   Rust file within 800 total lines. Review `.github/workflows/rust-ci.yml` against
   real workspace requirements; never bypass a malformed workspace member.
4. In `src/game.rs` and state migration, distinguish absent, valid, unreadable,
   and failed-write saves. Preserve current session/last usable data on failure,
   make retry/reset deliberate, and connect Plan 5's controls to real save status.
   Reject unsupported payloads without silently treating corruption as a fresh
   company. Cover selected world, portfolio, credits, research, knowledge,
   tutorial, buyers, ledger, and next IDs across reload. Retain supported legacy
   migrations; make unsupported/future-version behavior explicit.
5. **UI-11:** exercise notifications, overlay input isolation, orientation,
   rotation, fullscreen entry/re-entry, and the complete 1920x1080 journey. Inspect the fixed
   notification offset and capture text-scale override; fix demonstrated issues,
   not speculative ones. Record fresh evidence with established capture tooling.
6. Run the human replay protocol below; feed failures to Plans 3-5 and rerun the
   affected evidence. Freeze demo scope after it passes. Align README,
   `game_page.json`, thumbnail, version labels, and actual shipped controls.
   Confirm the real itch target/channels if requested; validate wrapper behavior
   and deployment destination before the future required no-argument publish.

## Accepted slices

### Data library and test migration — 2026-10-02

Accepted only [the data-test work order](work_orders/PLAN6_DATA_TEST_MIGRATION.md)
against source baseline `b3d4aa7` in the actual checkout on `master`. A real
`src/lib.rs` exposes `data`, the binary imports it, and the two data tests run
through that API in `tests/data_loading.rs`. Independent review confirmed both
test bodies are unchanged and production data code differs only in module
ownership/test wiring. The other six suites, assets, manifests, both lockfiles,
workspace configuration and empty source-gate exception list are unchanged.

Baseline: 45 binary tests and two existing integration tests passed. After the
move: 43 binary tests, two data tests and the same two integration gates passed
(47 total), with each data test discovered once. Formatting, Clippy with
`-D warnings`, focused data tests and the full suite passed. The largest Rust
file remains 710 physical lines. The required no-argument `publish.ps1` passed:
Windows and WebGL releases were packaged and deployed to
`\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`.

No fresh browser, touch, screenshot or native launch evidence was required or
collected for this source-only slice. The Luna role requested `gpt-6-luna` at
`xhigh`; delegation exposed no independent runtime model/effort metadata.
Task 1 remains open for the other six suites; the broader gates below remain
open. No subsequent slice was started.

### Semantic data validation — 2026-10-02

Accepted [the semantic-validation work order](work_orders/PLAN6_SEMANTIC_DATA_VALIDATION.md)
from `adf138e`. The loader now rejects unusable catalogues, invalid identities,
costs, ranges, colors and effects, unknown knowledge/research references, cycles
and unreachable tool unlocks. Shared knowledge/analysis names preserve runtime
rules, and the default research branch is the existing `frontier` key. Ten stale
tool aliases now resolve to their already-effective same-name research nodes.
Independent comparison preserved all 208 current tool/research relationships.

The original 47 tests remain, with five new validation cases (52 total). Formatting,
Clippy, focused tests, full tests and the unchanged source-size gate passed;
the lead independently observed all 52 passing. The largest Rust file is 710
lines, and reviewed functions stay within 100 lines. The no-argument publisher
packaged Windows/WebGL releases and deployed to the local preview at
`\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`.

No UI/runtime interaction or human-playtest evidence is claimed. The user's
1920x1080 fullscreen target is recorded for later UI work. Remaining test
migrations and all broader acceptance gates stay open. The configured Luna
worker requested `gpt-6-luna`/`xhigh`; runtime metadata was not exposed.

### State library and test migration — 2026-10-02

Accepted [the state-test work order](work_orders/PLAN6_STATE_TEST_MIGRATION.md)
from `4a158c4`. The binary and six integration suites share the library state
module. All 27 original tests and their fixture are preserved, with only six
calls adapted to explicit Standard intensity. The unused forwarding method and
source test wiring are removed; the production planet constructor is now an
intentional public API. Gameplay, RNG and save behavior are unchanged.

Independent diff/body comparison and size checks passed. Formatting, Clippy
across all targets and the full 52-test suite passed (16 binary, 36 integration).
The largest Rust file remains 710 lines. The no-argument publisher built and
packaged Windows/WebGL releases and deployed to the same local preview. No
fresh UI/runtime or human-playtest evidence is claimed. Five source suites
remain; broader milestone gates stay open.

The user's approved disclosure policy was recorded in Plans 3/5 during this
slice and remains future implementation work. Worker settings requested
`gpt-6-luna`/`xhigh`; runtime metadata was not exposed.

### Remaining runtime test migration — 2026-10-02

Accepted [the runtime-test work order](work_orders/PLAN6_RUNTIME_TEST_MIGRATION.md)
from `78bf5dc`. The binary now uses the library artwork/game/UI modules as well
as data/state. Narrow public APIs expose the existing mapping, capture, input
and deterministic visual policies to integration tests; rendering and game
method bodies are unchanged. Artwork parameter shadowing is also corrected.

All 15 useful remaining regression bodies and the planet fixture are preserved.
Four related capture bodies run through one case; the obsolete test-only market
label/helper is removed. The suite now has 48 integration tests and zero source
tests. Independent diff/body review, formatting, all-target Clippy, full tests
and the unchanged source-size gate passed. Largest Rust file: 710 lines.

The no-argument publisher built Windows/WebGL releases, packaged the same two
registered assets and deployed to the local preview. No fresh UI/runtime or
human-playtest evidence is claimed. Test migration is complete; oversized
handlers, UI, persistence and broader acceptance gates remain open. Worker
settings requested `gpt-6-luna`/`xhigh`; runtime metadata was not exposed.

### Action and capture extraction — 2026-10-02

Accepted [the dispatch/capture work order](work_orders/PLAN6_DISPATCH_CAPTURE_EXTRACTION.md)
from `bb640e6`. The 36-arm action dispatcher and capture setup now live in named
child modules with private intent/fixture helpers. Independent comparison
preserved every action body, capture statement and fixture, their order, all
other Game methods and all 48 tests. The dispatcher is 57 lines, capture entry
18; the largest Rust file remains 710 lines.

Formatting, all-target Clippy, full tests/source-size gate, PowerShell parsing
and diff checks passed. The capture wrapper forwards existing size/fullscreen
options. Hidden native fullscreen captures of Workshop, Company and advanced
tools were inspected at an actual 1920x1080 with Standard text; the launched
process exited cleanly. A windowed attempt yielded 1920x1061 and was replaced
in place by the fullscreen evidence. Existing UI audit issues remain visible;
no browser, Large-text, touch or human acceptance is claimed.

The no-argument publisher built and packaged Windows/WebGL and deployed to the
authorized local preview. Task 3 remains open for the other standards work and
CI review. Luna was requested as `gpt-6-luna`/`xhigh`; runtime metadata was not
exposed.

## Acceptance and verification

- [ ] **Automated:** migrated rule suites, invalid-data coverage, source-size,
  formatting and Clippy pass in the actual checkout. Persistence cases cover
  current round-trip, supported legacy migration, malformed/future payloads,
  write/load failures without destructive mutation, and reset/restart behavior.
  Keep failure fixtures/helpers in `tests/`, using toolkit seams where available.
- [ ] **Real browser:** on a test company, reload/close/reopen after purchase,
  intervention, sale/salvage, research, and partial orientation. Verify missing,
  corrupt, and unavailable storage plus failed write and retry. Confirm reset
  cancellation and deliberate restart; do not overwrite a real player's save.
  Unit serialization tests do not prove browser storage behavior.
- [ ] **UI proof:** all five modes, Home, Settings and recovery at 1920x1080
  fullscreen, Standard/Large text and dense/blocked states.
  Touch works without keyboard/hover; overlays cannot trigger background actions.
  Capture directly in `docs/verification/` and record tested device/browser limits.
- [ ] **Human replay:** at least two people unfamiliar with the game each play
  three contrasting deals, earn a species branch, use an unlocked capability,
  and return for another session. Record choices, cash/investment/results,
  confusion, repetitive dominant
  routes, and why they continued or stopped. Ask whether later decisions changed
  and whether another deal was appealing. Report disagreement; do not average
  away a stuck player or claim a sample proves broad commercial appeal.
- [ ] **Release:** `.\publish.ps1` without parameters succeeds and its actual
  browser output is checked; Windows output launches. Package assets and local
  save behavior match documentation. If itch distribution is included, its real
  target and channels are configured and separately verified. Any unavailable
  device, storage-failure case, publisher, or channel remains an explicit blocker
  or limitation, never an assumed pass.

## Risks and decisions

Migration permissiveness, toolkit failure seams, and real browser storage policy
may require focused fixes. Treat notification/modal concerns as inspection gaps
until reproduced. **Decisions:** demo payoff/continuation policy, distribution
destination/channels, and version-label policy. Default to the existing loop with
continued play after first earned capability; paid expansions and revenue claims
remain outside this release. These broader gates remain open; accepted slices
are recorded above.
