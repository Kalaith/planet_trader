# 3. Acquisition and workshop strategy

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-02, UI-03,
UI-05, UI-06**. Historical status: shipped; remaining acceptance is open.

## Outcome, evidence, and gap

Players choose a plausible deal, understand rough interventions and their cash
risk, and can abandon a bad investment deliberately. Generated offers,
multiple owned worlds, intensity unlocks, bounded effects, and salvage already
exist in [state.rs](../src/state.rs) and
[terraforming.rs](../src/state/terraforming.rs). Workshop now displays one shared
forecast covering primary and side effects, targets, cost and remaining cash.
Outcomes are deterministic; uncertainty belongs to forecasts. The portfolio
has visible three-world paging; salvage is immediate,
and acquisition always says composition analysis is locked.

## Scope and dependencies

Keep coarse starting tools, earned intensity/precision, existing six axes, and
contextual inspection. Do not add simulation variables, stochastic failures,
survey timers, or an upgrade checklist. Plan 2 provides screen briefs/metrics;
this plan provides the forecast content contract before fullscreen composition.
Plan 6's test/data foundations precede new coverage/config changes. Coordinate
eligibility with Plan 4 and disclosure capabilities with Plan 5.

## Disclosure decision — settled 2026-10-02

The user approved the following policy for Plans 3 and 5. These are the rules
for upcoming implementation, not a claim that current UI already meets them.

| Progress | Visible information and controls |
| --- | --- |
| Always | All six current environmental readings, buyer requirements, eligibility, prices and cash consequences stay visible where they inform the decision. Show affected axes and side effects; research must not conceal purchase/spending risk. |
| Before analysis research | Standard intensity only, with rough outcome ranges. |
| Atmospheric Chemistry | Narrower outcome ranges; Standard intensity remains the starting control. |
| Planetary Systems Modeling | Further forecast precision and Low/Standard/Heavy intensity. |
| Precision Climate Grid | Exact forecasts of actual bounded results; the existing precision tool remains governed by its current unlock relationship. |

Use descriptions of implemented effects in place of unsupported atmospheric
composition and stability promises. Existing six-axis facts can be explained
more clearly as research advances; do not invent chemistry, stability variables
or random intervention failure. Preserve saved research identities, prices and
the current progression order when expressing this policy through typed data.

## Ordered tasks

1. **State/data foundation accepted 2026-10-02 (UI-02 remains open):** extract a named authoritative intervention forecast from
   `src/state/terraforming.rs` for `src/ui.rs`/`src/ui/workshop.rs`. Cover primary
   and side effects, combined affected axes, intensity, bounds, consistent units,
   cost and remaining cash. Enforce research-gated intensity in state/action
   validation. Keep early ranges and late exact forecasts honest;
   verify actual bounded changes fit the disclosed result. Store multipliers
   and uncertainty in typed, validated JSON rather than duplicate UI rules.
2. **Bounded implementation accepted 2026-10-02; broader live gates below remain open:**
   put that one preview beside Apply and the affected current/target values.
   Explain insufficient funds. Remove duplicate tool forecasts and irrelevant
   controls in the empty state; lead with Scan. Keep the world dominant and
   secondary detail on selection. Apply Plan 2's 1920x1080 fullscreen metrics.
3. **UI-03:** add a visible recovery disclosure, separate from navigation, using
   the state salvage calculation. Show investment, recovered credits, and loss;
   confirm/cancel against the intended planet ID before mutation/autosave.
4. **Bounded implementation accepted 2026-10-02 (UI-05 live gates remain open):**
   tool rendering/input clipping, bounded Up/Down and wheel routing by active
   mode and actual list bounds are implemented. Portfolio Previous/Next,
   range/count and disabled ends share a three-world page policy. Selection
   and return paths reveal the active world; successful sale/salvage clamps
   the page. Manual browsing remains independent of the active selection.
5. **UI-06:** simplify `src/ui/acquisition.rs` and
   `src/ui/overlays/purchase.rs`. Show purchase price/reserve beside Acquire;
   label sub-4/6 routes ineligible and margins as excluding future engineering.
   Use the shared sale/route result. Replace unconditional locked prose with
   earned information or an honest discovery hint. Apply the approved disclosure
   table above; do not conceal purchase risk to make early UI sparse.

## Acceptance and verification

The [intervention-contract slice](work_orders/PLAN3_INTERVENTION_CONTRACT.md)
is accepted from `b94931c`. Loaded, validated engineering rules drive shared
forecast/execution projection and intensity access; all affected axes, bounds,
cash and side effects are represented. Formatting, all-target Clippy and all
55 integration tests passed, as did the Windows/WebGL local preview publisher.
Fresh 1920x1080 fullscreen Standard-text native captures preserve the existing
beginner/advanced screens. That slice left renderer integration to task 2.

The [Workshop preview slice](work_orders/PLAN3_WORKSHOP_PREVIEW.md), based on
`4d8f5c8`, now consumes the complete forecast. It keeps six current readings and
buyer targets visible, marks side effects, rounds ranges outward, and places
cost/current/remaining credits beside Apply with an explicit shortfall. Empty
and owned-but-unselected states preserve explicit world selection. Tool rows
share clipped drawing and input; stale offsets normalize before stepping.
Typed required JSON owns the new copy and the two Workshop tutorial hints.

Formatting, all-target Clippy with warnings denied, and all 66 integration/source
gate cases pass. The no-argument publisher built and packaged Windows/WebGL and
deployed the local Preview successfully. Eighteen fresh Standard/Large native
captures are 1920x1080; their process exited. Independent review corrected
range-column fit, planet-decoration overlap and the tutorial/portfolio gap.
The bounded browser flow acquired and activated a world, previewed Heat
Generator and applied it once. Temperature, atmosphere and water landed inside
their displayed ranges; available cash moved from 7767 to 7667 for a 100-credit
intervention. Visible Settings cycled through Large/Compact/Standard/Large,
and the final console contained no warnings or errors.
Functional observations used the 1920x855 CSS fallback. A 1920x1080 viewport
override reached that canvas/buffer size but its visible screenshot clipped.
Physical browser fullscreen, actual touch, advanced live flows and human
evidence remain open. See the work order for the observation limits.

The [portfolio paging slice](work_orders/PLAN3_PORTFOLIO_PAGING.md), based on
`e2e3569`, adds visible access to later worlds and reconciles view offsets after
selection, purchase, load/Continue, Workshop entry and successful removal.
Half-open clipped row bounds prevent hidden-row and double-selection edge
clicks. Required typed JSON owns navigation copy. Formatting, all-target Clippy
and the full test suite passed; the work order records the final test-only
cleanup and browser limits. Fourteen fresh native captures cover first/last,
unselected, after-removal and retained Workshop states at 1920x1080 Standard
and Large. Their process exited. Windows/WebGL local preview publishing passed.
Human playtesting and the broader browser/fullscreen/touch protocol remain open.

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

The disclosure policy above is approved. Clamping or shared effect
keys can make naive delta previews misleading. Confirmed salvage must remain
reachable even when normal spending is blocked.
