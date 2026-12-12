# Planet Trader TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

The selected presentation target remains 1920x1080 with Standard/Large text.
Source paths are relative to the game repository.

- [ ] **P1 — UI-02: Verify authoritative Workshop forecasts.** Use agent-driven local browser input
  against `src/ui/workshop/` for every unlocked intensity, multi-effect tools, credit shortages, and
  environmental limits. Compare the complete disclosed forecast to resulting state; fix only
  reproduced discrepancies.

- [ ] **P1 — UI-03/UI-05: Finish salvage and portfolio interaction proof.** Salvage confirmation and
  owned-world paging are implemented. Exercise cancel/confirm, repeated input, last-item removal,
  selection recovery, and save/reload through `src/game/actions.rs` and Workshop views; preserve
  cash/world state on cancellation.

- [ ] **P1 — UI-01/UI-07: Complete Market's decision layout.** In `src/ui/market_deck.rs`, put cash,
  eligibility, price, and the selected world's comparison beside Close Deal. Explain buyer rotation
  and blocked sales without nested duplicate facts.

- [ ] **P1 — UI-09: Finish Company save/history controls.** Refine `src/ui/company.rs` so Save/Load
  and history are reachable, errors remain actionable, and the record does not compete with the
  current transaction. Keep save management separate from reset/new-company confirmation.

- [ ] **P2 — UI-06/UI-10: Finish acquisition and research comparisons.** Recompose
  `src/ui/acquisition.rs`, purchase overlays, and `src/ui/research.rs` around one selected
  offer/capability with exact cost, prerequisites, unknown information, and consequences.

- [ ] **P2 — UI-08: Retire completed coaching and retain Help.** Tie tutorial guidance to actual
  actions and current visible labels in `src/ui/tutorial.rs`; let returning players reopen the
  relevant explanation.

- [ ] **P2 — Finish typed configuration and copy.** Externalize remaining generation,
  sale/salvage/research rewards, rank thresholds, contract counts, labels, and feedback. Preserve
  the accepted engineering forecasts and semantic validators.

- [ ] **P2 — UI-04/UI-11: Verify the complete 1080p journey.** Use a headless 1920x1080 canvas with
  Standard/Large text and agent input for all modes, Help, Settings, purchase/reset/salvage dialogs,
  and recovery. Reproduce rendering/picking discrepancies before changing layout; refresh affected
  evidence and split remaining long render functions as needed.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The hidden 1920x1080 run settled at 1904x1022. The fallback capture is 1280x720.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `shared_settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
