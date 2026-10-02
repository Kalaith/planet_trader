# Plan 3: one complete Workshop intervention preview

Status: accepted for this bounded implementation; broader browser/touch and
human acceptance gates remain open.
Starting revision: `4d8f5c8`, clean `master`, verified 2026-10-02.
Parent: [Plan 3](../MILESTONE_3_ACQUISITION_WORKSHOP.md), task 2 / UI-02,
plus the tool-list containment and wheel-routing portion of task 4 / UI-05.
Uses the accepted forecast contract and shared shell/Settings metrics.

## Assignment and ownership

Astra owns design, scope, independent review, documentation, local publishing
and the commit. The single configured `planet_trader_luna` worker implements
at `gpt-6-luna` / `xhigh` and performs most tests, Clippy, captures and behavior
observations. You are not alone in the checkout: preserve others' edits. Do not
delegate, commit, push, publish, change milestone status or start another slice.

Worker allowlist:

- `src/ui/workshop.rs` and cohesive new named files under `src/ui/workshop/`:
  composition, tool picker, complete preview, presentation and layout/input
  policy. No `mod.rs`. Keep each responsibility small enough for review.
- `src/ui.rs`: imports/exports, remove the obsolete `effect_forecast`, and
  route optional wheel input by actual Workshop list bounds and active mode.
- `src/ui/deck.rs`: remove Workshop from the temporary header-cash condition;
  keep Market's cash until its own slice. `src/ui/metrics.rs`: reuse the current
  scale and update its module-purpose comment if needed; no unrelated metrics.
- `src/ui/tutorial.rs`: only Workshop SelectPlanet/UseTool anchors, exact
  visible-control wording and placement needed by this new composition.
- `assets/data/ui_text.json`, `src/data/ui_text.rs`, a cohesive new
  `src/data/workshop_text.rs`, and `src/data.rs`: required typed Workshop copy,
  field-specific nonblank validation and exports. Reuse the toolkit loader.
- `src/game/actions.rs`: only the ScrollTools clamp needed to make visible
  scrolling work from stale/oversized offsets. Keep the existing action type.
- `src/state/terraforming.rs` and `tests/state_intervention.rs`: remove only
  `forecast_delta_range` and its obsolete isolated assertion/import after its
  last production caller is removed. Preserve all eight meaningful state tests
  and their authoritative forecast/execution coverage.
- `src/game/capture.rs`, `src/game/capture_scene.rs`, `tests/capture_scenes.rs`:
  supported Workshop fixtures below, with existing presets preserved.
- `tests/workshop_preview.rs` (new), `tests/ui_input.rs`,
  `tests/data_validation.rs`, `tests/support/intervention.rs` and
  `tests/support/state_data.rs`: meaningful presentation/input/required-copy
  regressions and shared fixtures only.
- Stable `docs/verification/ui_<scene>.png` captures for the scenes below and
  their `_large` equivalents; replace existing matching states directly.

Astra owns this work order, plans, TODO and README. Ask before expanding the
allowlist. No save/economy/progression schema or rule changes, new simulation
variables, dependencies, manifests, workspace, shared toolkit, art, publisher
or browser-host changes. Portfolio paging/clamping after removal, confirmed
salvage, market quoting, acquisition and full tutorial redesign follow later.

## Design contract

Follow the [accepted Workshop brief](../PHASE_1_DESIGN.md#workshop). The supported
size is 1920x1080 fullscreen, Standard and Large text; both normal/minimum use
that size. Keep 1280x720 logical coordinates and toolkit pointer conversion.

### Composition and states

1. The active world and its complete intervention preview are the two leading
   areas. Use a quiet compact tool picker as support. Remove repeated command
   headings, expanded descriptions/forecasts in tool rows, the duplicate Market
   button (the phase tab remains visible), and orbit lines that cross text.
   Retain current artwork at a useful radius of at least 154 logical pixels.
2. Reserve the shared shell at y<120. A suitable bounded composition is a
   roughly 244-wide left picker, a 366-wide world region, and a 572-wide preview,
   with 20-pixel gaps. Adjust spacing within this budget when text measurement
   requires it; do not shrink body/supporting text below shared 14/12 metrics.
   Keep primary controls at least 32 logical pixels high, including scroll
   buttons. At the supported canvas that is at least 48 CSS pixels.
3. Place the world name/type/investment above the planet. Keep the owned-world
   selector below it; the existing three visible worlds may use stacked full-
   width rows so long names remain readable. Preserve the existing inventory
   wheel path; visible portfolio paging is the next UI-05 portion. Selection
   remains explicit: purchasing a world does not activate it, and sale/salvage
   clears the active selection. When worlds are owned but none is active, keep
   their selector visible and ask the player to select one. Do not treat this
   state as an empty portfolio or change purchase/selection behavior.
4. With no owned worlds, hide irrelevant tool, intensity and forecast controls.
   Give the empty world area one strong Scan contracts action using the existing
   OpenPurchase intent. With an active world and no selected tool, retain all
   six current readings and buyer targets, with one concise selection prompt.
5. Keep existing SALVAGE reachable as a quiet separate recovery control by the
   world/investment, outside the Apply or navigation group. Preserve its current
   action for now; confirmation/loss disclosure is the next dedicated slice.
   Do not claim recovery acceptance from this relocation.

### One honest preview

6. Call `GameSession::forecast_intervention` for the selected unlocked tool and
   current intensity. The renderer consumes its outcomes, cost, current cash,
   remaining cash and analysis level. Do not reconstruct primary/side effect
   math or reveal a private exact result at early analysis levels. Remove both
   legacy primary-only previews and the obsolete shared formatter.
7. Show one selected tool title and wrapped description in the preview, then a
   six-axis comparison of current values, after values/ranges and buyer targets.
   Show the net change range for each affected axis and a clear text/symbol
   indication for axes that include side effects. A concise legend is acceptable
   if it avoids repeating a long label in every row. Unaffected axes remain
   visible and are explicitly unchanged; do not clamp/recompute them locally.
   Do not duplicate the entire forecast in the tool picker or world region.
8. Water values/targets use percent and changes use percentage points. Keep
   temperature C, atmosphere ATM, gravity G, and existing radiation/biosphere
   units consistent. Range formatting must round outward rather than narrow
   disclosed uncertainty. Exact analysis shows a single value at the same
   precision as its current readout. Keep formatting/presentation in a small
   named pure seam for tests; no tuple-based forecast or generic formatting
   framework. No new glyph outside the prepared font set without review.
9. Use the actual selected buyer if its ID still exists. Otherwise use the
   existing compatibility-first route helper as a clearly labelled suggested
   target. Label the buyer once above its target column; omit a profit/payout
   recommendation here because shared eligibility quoting belongs to Plan 4.
   If no buyer exists, use an honest no-target state. The selected buyer can
   survive a return from Market to Workshop; preserve that behavior.
10. Keep forecast confidence visible: rough, improving, high or exact, driven
    by the returned analysis level. Preserve Standard-only early access and
    existing Systems Modeling gating for Low/Heavy. Place current credits,
    intervention cost and projected remaining credits beside Apply. Show the
    exact shortage when funds are insufficient and disable Apply. If forecasting
    itself returns an error, show the reason and disable Apply; do not silently
    fall back to a misleading forecast. Do not change state rejection behavior.
    Move Workshop's one current-cash disclosure out of the shared header.

### Tool access and integration

11. Use fixed-height compact rows with tool name and cost, a selection marker,
    and no repeated intensity/description/forecast. Clip drawing with the
    toolkit's `VirtualUi::with_clip`; gate row input by the same viewport and
    row intersection. Keep visible Up/Down buttons in a separate strip with
    disabled end states. Every unlocked row must be reachable and selectable.
12. Normalize stored tool scroll before applying each step, then clamp to the
    current content extent. An oversized capture/stale offset must not require
    dozens of Up presses before moving. Share the layout/scroll policy rather
    than duplicate its constants in game actions. Route wheel input only in
    Workshop and only within the actual tool or owned-world rectangle. Preserve
    selection while scrolling; never let a clipped row intercept a header or
    scroll-strip click. This completes only tool containment, not portfolio
    paging or removal clamping.
13. Keep the existing tutorial progress semantics. Point SelectPlanet/UseTool
    at the new actual shared control rectangles and update their names from
    the same loaded copy. Show those two hints only when Workshop is visible.
    Place a compact hint within the world region, away from the forecast, cost,
    Apply and selector. If needed, it can temporarily occupy secondary world
    text space. Do not add dismiss/resume controls or redesign other steps.
14. All new/touched Workshop labels and hints belong in typed required JSON.
    Preserve tool/research identities, existing content rules and unrelated
    text. Keep functions <=100 lines, Rust files <=800 physical lines, purpose
    comments, named results and <=3 parameters where practical.

## Acceptance and verification

Preserve the 57 existing integration/source-gate cases. Add roughly five focused
presentation cases covering six-axis disclosure, side effects/unchanged values,
water units/outward rounding, selected/suggested/absent targets, exact versus
rough output and cash/error blocking. Group related inputs where useful. Reuse
the accepted state forecast tests; do not duplicate simulation tests or mirror
coordinates. Extend meaningful input tests for active-mode routing, clipping
and bounded scrolling from first/last/stale offsets. Extend required-copy and
capture policy coverage only where behavior changes.

Run from the actual checkout:

```powershell
cargo fmt --check
..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings
..\rust_management\cargo.ps1 test
.\scripts\capture_ui.ps1 -Scenes @('gameplay','biosphere','advanced','workshop_multi','workshop_poor','workshop_bounds','workshop_unselected','workshop_no_tool','tutorial_workshop','gameplay_large','biosphere_large','advanced_large','workshop_multi_large','workshop_poor_large','workshop_bounds_large','workshop_unselected_large','workshop_no_tool_large','tutorial_workshop_large') -Frames 60 -WindowWidth 1920 -WindowHeight 1080 -Fullscreen
```

Preserve `gameplay` empty, `biosphere` beginner Heat Generator and `advanced`
exact Low Precision Climate Grid at the bottom of the tool list. Add:

- `workshop_multi`: researched Heavy Ice Comet Bombardment (temperature, water,
  atmosphere), with a selected buyer, the advanced tool collection and
  123456789 credits to exercise all cash fields together.
- `workshop_poor`: beginner Heat Generator, 50 credits against its 100 cost.
- `workshop_bounds`: researched Heavy Heat Generator at temperature 199,
  atmosphere 2.99 and water 0.01, showing bounded after values.
- `workshop_unselected`: owned worlds but no active selection; include a long
  world name. Keep the selectors usable and engineering controls irrelevant.
- `workshop_no_tool`: active world, no tool selected, current values/target shown,
  with 123456789 credits to exercise large-balance text at both settings.
- `tutorial_workshop`: active Heat Generator with UseTool guidance, no overlap
  with values, Apply or portfolio. Preserve the actual tutorial state machine.

Inspect every new capture at both sizes, actual dimensions, fit/attention/units,
and launched process exit. Capture only supported reachable state combinations.
Use the established wrapper and stable paths; no scratch files or backups.

Return implementation/native results and wait for review. Astra reviews and
runs the no-argument local publisher. Then use the loopback test origin for
bounded browser checks through actual visible controls: owned-but-unselected
activation, Heat Generator selection, displayed side effects and cash, Apply
and after values, tool scrolling, Settings Large, and lack of texture errors.
Use reachable research/intensity states if available without save injection;
state tests/native fixtures cover what the short live flow cannot reach.
Report each observed versus unobserved case explicitly. Exact browser fullscreen
and touch remain unproved if the tool only provides the CSS fallback and clicks;
do not repeat the prior long fallback investigation. No human-playtest claims.

Astra accepts only evidence-backed criteria, records remaining gates, updates
the work order/Plan 3/TODO and commits all project changes before the next slice.
Report actual commands/exits, files/symbols, test totals, images/process cleanup,
browser dimensions/control observations, limitations and requested versus
independently exposed model/effort metadata. Stop for scope uncertainty or a
real unresolved blocker; do not work around workspace/tool failures.

## Implementation and native review — 2026-10-02

The implementation starts from `4d8f5c8`. Astra reviewed the actual diff, new
modules and regressions, then returned corrections to the same Luna worker.
The configured assignment was `planet_trader_luna`, `gpt-6-luna`, `xhigh`;
independent runtime model/effort metadata was not exposed.

### Accepted behavior

- `src/ui/workshop.rs` composes the empty, owned-but-unselected and active-world
  states. The active world retains a 154-logical-pixel planet radius. Decoration
  is clipped below metadata, and the two Workshop tutorial hints use shared
  control rectangles and leave the portfolio heading readable at Large text.
- `presentation.rs` formats the authoritative forecast using named results.
  All six readings and selected/suggested buyer targets remain available.
  Side effects are marked, unaffected axes say Unchanged once, and float-to-
  display conversion uses f64 before outward rounding. Water changes use pp,
  with a percentage-point legend. Research determines range precision.
- `preview.rs` renders one tool description and comparison beside current cash,
  cost, remaining cash and Apply. Insufficient cash shows the exact shortage;
  forecast errors show their reason and disable Apply. No-tool state retains
  current readings, targets and current cash. Workshop header cash was removed.
- `layout.rs` and `picker.rs` share tool rectangles, clipping and input bounds.
  Up/Down remain outside the viewport; action handling normalizes stale scroll
  before stepping. Wheel routing checks Workshop mode and the actual visible
  list rectangles. Portfolio paging and confirmed recovery remain later work.
- Typed required `WorkshopText` uses the existing toolkit JSON loader and
  field-specific validation. The obsolete primary-only formatter and its single
  isolated assertion were removed; all eight state intervention cases remain.

### Checks and evidence

Luna ran `cargo fmt --check`, shared-wrapper all-target Clippy with `-D warnings`,
and the full shared-wrapper test suite after the final source corrections;
each exited 0. There are 66 integration/source-gate cases: the previous 57,
five presentation cases, three input cases and one capture-preset case.
Existing data validation also covers required Workshop copy. Range enclosure,
partially clipped input, empty list routing and stale offset recovery have
direct assertions. Astra independently checked touched/new function lengths;
none exceed 100 physical lines. The 800-line source gate remains exception-free.

The exact 18-scene capture command above exited 0 after final corrections.
All PNGs are 1920x1080, and the launched process (PID 28772) exited; Astra also
verified that exit. Luna inspected every Standard/Large pair. Astra inspected
the forecast, selected/suggested target, empty/unselected, high balance,
shortfall, tutorial and boundary states, and rechecked the final corrected
Large tutorial and boundary images. Stable evidence is under `docs/verification/`:

| Scene | Evidence in addition to ordinary layout |
| --- | --- |
| `ui_gameplay{,_large}.png` | Empty portfolio, centered Scan, irrelevant controls hidden |
| `ui_biosphere{,_large}.png` | Rough Heat Generator forecast, atmosphere/water side effects |
| `ui_advanced{,_large}.png` | Exact Low Precision Climate Grid, last tool reachable in clipped list |
| `ui_workshop_multi{,_large}.png` | Heavy Ice Comet, selected buyer, 123456789 credits |
| `ui_workshop_poor{,_large}.png` | 50 credits, 100 cost, 50-credit shortage, disabled Apply |
| `ui_workshop_bounds{,_large}.png` | Exact Heavy Heat, temperature 199 to 200, atmosphere 2.99 to 3, water 1% to 0% |
| `ui_workshop_unselected{,_large}.png` | Long owned-world name and explicit activation guidance |
| `ui_workshop_no_tool{,_large}.png` | Six current readings/targets and large cash balance without a forecast |
| `ui_tutorial_workshop{,_large}.png` | UseTool anchors, unobscured Apply, hint clear of owned-world heading |

Astra ran `.\publish.ps1` with no arguments; session 14580 exited 0. Windows
release, WebGL release, packaging and local Preview deployment succeeded.
No external publication occurred. Project/workspace manifests, lockfiles and
root Cargo configuration retain their starting hashes.

### Browser review and limits

Luna used the rebuilt local preview at `http://127.0.0.1:56461/planet_trader/`.
The existing test charter was continued; a New Company warning was canceled,
and no save was replaced. Visible controls opened the five phase tabs, scanned
offers, acquired Gliese 667Cc for 2233 credits and activated it from the owned-
world selector. Heat Generator at Standard intensity showed:

| Reading | Before | Forecast after | Observed after one Apply |
| --- | --- | --- | --- |
| Temperature | 21.4 C | 28.9 to 34.0 C | 31.4 C |
| Atmosphere | 0.12 ATM | 0.16 to 0.19 ATM | 0.17 ATM |
| Water | 23% | 16 to 19% | 18% |
| Available credits | 7767 | 7667 after the 100-credit cost | 7667 |

Investment increased from 2233 to 2333 credits. The post-action preview showed
7567 as the projected balance for another application, not the actual current
cash. Astra queried that distinction during review and the worker checked its
observed sequence; only one Apply occurred. Settings cycled Large, Compact,
Standard and Large through its visible value control, and Close worked. The
final console query returned no warnings or errors, including deleted-texture
errors. The routine verification tab was closed after the viewport reset.

The documented viewport override produced a 1920x1080 canvas CSS size and
backing buffer, but the ordinary browser screenshot clipped at 1920x855.
The override was reset and the functional flow used the visible 1920x855
canvas/backing buffer. The host Play full screen control used CSS
expansion; `document.fullscreenElement` stayed false. This does not establish
physical 1920x1080 browser fullscreen or actual touch input.

The early charter did not unlock the advanced tool collection/intensities.
Dense tool access, advanced live intensity/boundary/shortfall flows and the
complete orientation remain broader browser gates. Native fixtures and state/
presentation tests cover those forecast states. The existing charter stayed
at the Read Demand tutorial step; the two revised Workshop hints have native
capture evidence, not a newly completed live orientation. Human risk explanation
and playtesting remain open. Portfolio paging and confirmed salvage are next.
