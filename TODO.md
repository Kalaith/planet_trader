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

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Market UI-01/07** (`src/ui/market_deck.rs`, `src/ui/deck.rs`).
  Drop repeated world headers and nested profile frames. Put the globe beside one
  buyer comparison with cash, eligibility, price and Close Deal. Defer other
  buyers’ needs. Explain rotation and blocked sales. Check no world and last buyer
  at Large.

- [ ] **Workshop UI-02** (`src/ui/workshop.rs`, `src/ui/workshop/picker.rs`, `src/ui/workshop/preview.rs`, `src/ui/workshop/world.rs`).
  Remove repeated environment plates and defer untouched attributes. Keep the
  planet central with selected intensity, complete before and after effects,
  limits and cost beside Apply. Use the forecast checks above for advanced and
  biosphere tools.

- [ ] **Company and salvage UI-03/05/09** (`src/ui/company.rs`, `src/ui/overlays/salvage.rs`, `src/ui/overlays.rs`).
  Replace equal ledger boxes with owned worlds and selected salvage consequence.
  Put history behind Records. Keep Save, Load and errors reachable apart from
  reset or new-company confirmation. Check final removal, cancellation and failed
  write.

### P2

- [ ] **Acquisition and research UI-06/10** (`src/ui/acquisition.rs`, `src/ui/overlays/purchase.rs`, `src/ui/research.rs`).
  Scanner captions repeat discovery state. Remove secondary ribbons and unselected
  offer prose. Keep one world or capability, exact cost, prerequisites, unknowns
  and consequences by confirmation. Check insufficient credits and locked
  research.

- [ ] **Home and teaching UI-08** (`src/ui/home.rs`, `src/ui/tutorial.rs`).
  Remove extra coaching frames and retire steps after the matching labelled
  action. Keep entry and visible Help beside the current decision. Test first
  purchase and lesson reopening.
