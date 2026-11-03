# Plan 3: disclose and confirm salvage recovery

Status: implementation authorized by the 2026-10-04 request to continue documented next steps.
Starting revision: `e830f39`, clean `master`.
Parent: [Plan 3](../MILESTONE_3_ACQUISITION_WORKSHOP.md), task 3 / UI-03.

Verification constraint added by the user on 2026-10-04: do not launch fullscreen
windows. Prefer headless or web GUI verification. Use only the capture wrapper's
hidden default without `-Fullscreen`; retain the 1920x1080 render size. Do not
toggle physical browser fullscreen. Fullscreen acceptance remains unverified.

## Ownership and boundary

Astra owns design, independent review, documentation, local publishing and the
commit. One `planet_trader_luna` worker at `gpt-6-luna` / `xhigh` implements and
performs most tests, Clippy and native observations. You are not alone in the
checkout; preserve others' edits. Do not delegate, commit, push, publish, edit
milestone status or start another slice.

Worker allowlist:

- `src/state.rs` and a cohesive new `src/state/salvage.rs`: authoritative quote
  and checked salvage mutation, preserving the existing economy and ledger.
- `src/game.rs`, `src/game/actions.rs`, and an optional named
  `src/game/salvage.rs`: transient confirmation lifecycle and action routing.
  Ignore saved fullscreen startup preference during toolkit capture so the
  wrapper owns capture visibility/dimensions without changing saved settings.
- `src/ui.rs`, `src/ui/overlays.rs`, new `src/ui/overlays/salvage.rs`, and
  `src/ui/workshop/world.rs`: overlay, visible controls, and modal input blocking.
- `assets/data/ui_text.json`, `src/data/workshop_text.rs`, and, only if required
  for exports/validation, `src/data.rs` / `src/data/ui_text.rs`: required typed copy.
- `src/game/capture.rs`, `src/game/capture_scene.rs`: supported salvage fixtures.
- New `tests/salvage_confirmation.rs`, existing `tests/state_market.rs`,
  `tests/state_guards.rs`, `tests/capture_scenes.rs`, `tests/data_validation.rs`,
  `tests/ui_input.rs` and existing `tests/support/` helpers: relevant regressions.
- Stable captures specified below, directly in `docs/verification/`.

Astra owns this work order, plans, TODO and README. Ask before expanding scope.
No dependencies, workspace/toolkit, publisher/host, art, save schema, sale rules,
balance or research changes. Do not create disposable files or alternate builds.

## Required behavior and design

1. SALVAGE opens a disclosure for the selected owned world. Opening and Cancel
   do not mutate the session or write a save. Show world name/artwork, total
   investment, exact recovered credits, and realized loss beside distinct
   CANCEL and CONFIRM SALVAGE controls. Explain that confirmation removes the
   world permanently. Preserve access with zero credits and no compatible buyer.
2. Introduce a named authoritative quote shared by the UI and mutation; retain
   existing investment normalization, 25% rounded recovery with 100 CR minimum,
   stats/history behavior and no research/reputation award. Represent profit/loss
   honestly even for unusually small investments where recovery exceeds cost.
3. Keep a transient pending quote in Game (or a small Game-owned controller),
   never in SaveData. It captures planet identity and the disclosed financial
   values. Confirmation validates the same still-selected owned planet and the
   same quote before mutating. Changed selection, removed world, changed
   investment and stopped session reject without financial/portfolio mutation.
   Consume pending confirmation on confirm/cancel, so repeated confirm is inert.
   Existing `salvage_current_planet` may delegate to the same checked path to
   preserve public API regressions; the UI dispatcher must only mutate through
   pending confirmation. Make the pure controller/state seam testable without
   constructing a graphics context.
4. While the modal is open, suppress underlying pointer, wheel, keyboard and
   queued gameplay actions. Confirm/Cancel are the only accepted UI intents.
   Reset/load/home/new-company view reset clears pending confirmation. Rejection
   dismisses stale confirmation with understandable loaded feedback. Success
   preserves existing tutorial progression, page clamping, buyer clearing and
   autosave, once; Cancel preserves selection and page.
5. Use the existing overlay/widget and 1920x1080 fullscreen metrics. Standard
   and Large must fit long world names and large numeric values. Keep the
   recovery decision dominant, with world context and financial consequences
   together. No duplicate Workshop forecast or unrelated controls in the modal.
   New player-facing labels/messages are typed, required, validated JSON.
6. Keep every Rust file <=800 physical lines, functions <=100 lines, empty gate
   exceptions and all tests/helpers under `tests/`. Extract cohesive salvage
   responsibilities rather than enlarging near-limit modules.

## Checks and evidence

Preserve existing coverage. Add approximately five cohesive controller/state
test groups covering: quote/calculation parity (rounding/minimum/normalized
investment); open/cancel with no session changes; exactly-once confirm against
the intended world and persisted ledger; stale identity/selection/financial
rejection and missing pending; recovery at zero credits/no buyer plus portfolio
reconciliation. Test the production seam, not copied implementation. Extend
existing typed-copy/capture/input cases where useful.

Add `salvage_confirm` (multiple worlds, long selected name, quote open),
`salvage_poor` (zero credits, no eligible buyer, quote open), and
`salvage_after` (confirmed last-page removal, remaining world selection reachable)
fixtures. Use production quote/controller logic in their setup. Capture all
three Standard and `_large`, plus `biosphere` and `biosphere_large` to show
the unchanged recovery entry, with the established hidden wrapper:

```powershell
cargo fmt --check
..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings
..\rust_management\cargo.ps1 test
.\scripts\capture_ui.ps1 -Scenes @('salvage_confirm','salvage_poor','salvage_after','salvage_confirm_large','salvage_poor_large','salvage_after_large','biosphere','biosphere_large') -Frames 60 -WindowWidth 1920 -WindowHeight 1080
```

Inspect every image/dimension and verify the game exits. Report exact output,
commands and failures without claiming an unrun check. Astra will review and
run `.\publish.ps1` without parameters for the local Preview, then assign a
bounded browser check if tooling is available. Existing local test charter
gameplay is allowed; do not reset/replace its save. The available IAB context
showed no charter, so a new company was created there through visible controls
for this test, without replacing a save. Browser physical fullscreen,
actual touch and human proof stay open unless observed. No external publishing.

## Acceptance and stop conditions

A player can inspect loss and cancel safely, or confirm exactly one disclosed
world for exactly the shown recovery. Stale/replayed confirmation cannot remove
a different world. Portfolio, tutorial and persistence effects remain coherent.
Accept the bounded implementation only on actual diff/check/capture evidence;
missing broader live evidence stays open in Plan 3/UI-03. Return requested
model/effort separately from independently exposed runtime metadata. Stop for
scope uncertainty or a genuine blocker; no scratch copies or fabricated checks.
Astra records accepted evidence and commits this slice before further work.
