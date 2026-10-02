# 3. Acquisition and workshop strategy

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-02, UI-03,
UI-05, UI-06**. Historical status: shipped; remaining acceptance is open.

## Outcome, evidence, and gap

Players choose a plausible deal, understand rough interventions and their cash
risk, and can abandon a bad investment deliberately. Generated offers,
multiple owned worlds, intensity unlocks, bounded effects, and salvage already
exist in [state.rs](../src/state.rs) and
[terraforming.rs](../src/state/terraforming.rs). Workshop forecasts pass only
`tool.effect` although execution also applies `side_effects`. Outcomes are
deterministic; uncertainty currently belongs to forecasts, not random tool
execution. The three-world portfolio needs visible paging, salvage is immediate,
and acquisition always says composition analysis is locked.

## Scope and dependencies

Keep coarse starting tools, earned intensity/precision, existing six axes, and
contextual inspection. Do not add simulation variables, stochastic failures,
survey timers, or an upgrade checklist. Plan 2 provides screen briefs/metrics;
this plan provides the forecast content contract before fullscreen composition.
Plan 6's test/data foundations precede new coverage/config changes. Coordinate
eligibility with Plan 4 and disclosure capabilities with Plan 5.

## Ordered tasks

1. **UI-02:** extract a named authoritative intervention forecast from
   `src/state/terraforming.rs` for `src/ui.rs`/`src/ui/workshop.rs`. Cover primary
   and side effects, combined affected axes, intensity, bounds, consistent units,
   cost and remaining cash. Enforce research-gated intensity in state/action
   validation. Keep early ranges and late exact forecasts honest;
   verify actual bounded changes fit the disclosed result. Store multipliers
   and uncertainty in typed, validated JSON rather than duplicate UI rules.
2. Put that one preview beside Apply and the affected current/target values.
   Explain insufficient funds. Remove duplicate tool forecasts and irrelevant
   controls in the empty state; lead with Scan. Keep the world dominant and
   secondary detail on selection. Apply Plan 2's 1920x1080 fullscreen metrics.
3. **UI-03:** add a visible recovery disclosure, separate from navigation, using
   the state salvage calculation. Show investment, recovered credits, and loss;
   confirm/cancel against the intended planet ID before mutation/autosave.
4. **UI-05:** in `src/ui/workshop.rs` and action handling, clip tool rendering
   and input together, add visible portfolio Previous/Next and position, clamp
   offsets after sale/salvage, and route optional wheel input by actual list bounds.
5. **UI-06:** simplify `src/ui/acquisition.rs` and
   `src/ui/overlays/purchase.rs`. Show purchase price/reserve beside Acquire;
   label sub-4/6 routes ineligible and margins as excluding future engineering.
   Use the shared sale/route result. Replace unconditional locked prose with
   earned information or an honest discovery hint. Agree an existing-facts
   disclosure table; do not conceal purchase risk to make early UI sparse.

## Acceptance and verification

- [ ] **Automated:** retain/add focused cases for complete bounded forecasts,
  intensity/analysis access, rejected spending without mutation, salvage
  cancel/confirm/stale selection, and acquisition eligibility/reserve accounting.
  Group related inputs; keep suites in `tests/` after migration.
- [ ] **Real browser:** compare Heat Generator and a multi-effect advanced tool
  at each unlocked intensity; observe before/after values and funds, including
  boundary clamps and insufficient credits. Early control remains coarse.
- [ ] **Touch/visual:** at 1920x1080 fullscreen and both text settings, access five worlds and all
  16 tools, first/middle/last rows, then sell/salvage and revisit. Hidden rows never
  receive input. Compare all five offers in beginner and researched states.
- [ ] **Recovery:** with no spare credits or eligible buyer, inspect/cancel/confirm
  salvage; exactly one intended world is removed and its ledger result persists.
- [ ] A player can explain the risk before spending and the changed outcome
  afterward. Complete shared checks/publish and refreshed Workshop/Acquire captures.

## Risks and decisions

**Decision:** which existing details become visible at each research tier.
Default to progressive explanation and forecast precision; change unsupported
composition promises instead of inventing chemistry. Clamping or shared effect
keys can make naive delta previews misleading. Confirmed salvage must remain
reachable even when normal spending is blocked.
