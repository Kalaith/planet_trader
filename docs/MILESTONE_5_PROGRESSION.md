# 5. Company and research progression

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-09, UI-10**.
Historical status: shipped in Phase 1; remaining acceptance below is open.

## Outcome, evidence, and gap

Players understand their past deals and choose research that changes the next
one, discovering detail gradually. [progression.rs](../src/state/progression.rs)
already implements non-spendable species knowledge, RP/credit costs,
prerequisites, ranks, and expanding scans. Analysis progression unlocks
intensities and precision. Company shows four ledger rows; the history modal
has no visible opening control and no complete browsing route. Load is
keyboard-only, and AUTOSAVE READY reflects slot existence rather than last-write
success. Research blockers and unknown branches still consume unclear UI space.

## Scope and dependencies

Finish existing discovery, capability feedback, company records, and visible save
controls. No additional currencies, branches, prestige loop, or completionist
research requirement. Plan 2 supplies layout, Plan 3 supplies disclosure/forecast
semantics, Plan 4 supplies reward truth, and Plan 6 supplies persistence failure
handling and test migration. Save UI and persistence state must ship together.

## Ordered tasks

1. **UI-10:** in `src/ui/research.rs`, emphasize known branches and the next
   capability. Consolidate unknown fields behind a visible discovery disclosure;
   show completed details on request. Name missing prerequisites and exact RP
   or credit shortages. Label knowledge as earned progress, not available funds.
2. Audit `assets/data/tool_research.json` against actual behavior. Replace
   name-based analysis/unlock checks with validated capability references in
   `src/data.rs` and `src/state/progression.rs`, preserving saved research identity.
   Align composition/stability descriptions with supported information under
   [the approved disclosure table](MILESTONE_3_ACQUISITION_WORKSHOP.md#disclosure-decision--settled-2026-10-02); preserve early Standard-only rough tools,
   earned Low/Heavy, and exact late precision.
3. **UI-09:** in `src/ui/company.rs`, `src/ui/overlays.rs`, `src/ui.rs`, and the
   dispatcher, add quiet Save/Load/confirmed reset management and visible View
   ledger. Explain unavailable Load. Browse all retained records (currently up
   to 50) by touch and inspect investment, cash flow, profit/loss, and knowledge.
   Represent unavailable legacy details honestly rather than fabricating them.
4. Use explicit unsaved/saved/failed persistence feedback from Plan 6, with retry
   or recovery visible after toasts expire. Consolidate repeated company metrics,
   reveal knowledge detail when earned/inspected, and centralize rank progress
   in state. Move rank thresholds, rewards, contract counts, and affected labels
   into typed JSON; update README/Settings/game-page control text.
5. Play an earned species branch and the frontier analysis path. Use an unlocked
   tool/intensity on a later deal; tune RP/credit/knowledge costs only if the
   existing path stalls or turns every purchase into an obvious checklist.

## Acceptance and verification

- [ ] **Automated:** preserve discovery thresholds and non-spendable knowledge,
  prerequisite/currency rejection without mutation, one-time research purchase,
  capability effects, and rank/scan progression. Retain save/ledger regressions
  under Plan 6's persistence coverage rather than duplicating them.
- [ ] **Real browser:** visit first-company, discovered, completed, all-branches,
  unmet-prerequisite, and each-currency-shortage states. Understand the next goal
  without a wall of locks; find each new tool/intensity in Workshop by touch.
- [ ] **Real browser:** Save -> change state -> Load, absent/failed-save feedback,
  reset cancel/confirm, and ledger paging beyond eight entries work visibly.
  Sale and salvage remain understandable after notifications disappear.
- [ ] **Human playtest:** an earned capability changes the choice or cost/risk
  of a later deal. A player can explain what they learned and why they chose
  this research over another intervention; unlocking everything is not the goal.
- [ ] Complete 1920x1080 fullscreen Standard/Large-text review, checks/publish, and Company and
  Research captures; Plan 6 separately proves storage and migration reliability.

## Risks and decisions

Research identity changes can invalidate saves; preserve compatibility during
data cleanup. The user approved the shared disclosure policy on 2026-10-02:
current readings, buyer requirements, prices and cash consequences stay visible;
research improves forecasts and unlocks intensities, with wording limited to
implemented effects. A hidden branch must still have a useful,
concise discovery hint; progressive discovery must not become an opaque grind.
