# Planet Trader implementation tasks

Execution order, dependencies, and release acceptance are in the
[milestone completion plans](docs/MILESTONE_PLANS.md). The six existing Phase 1
delivery names and the outstanding task IDs below are preserved; no completion
status changed during planning.

## UI_STYLE review — 2026-09-20

### Evidence, scope, and implementation order

This is an audit of source at `12be2b7` against the updated local shared
`AGENTS.md`, `UI_STYLE.md`, `CODE_STANDARDS.md`, and
`GAME_DEVELOPMENT_GUIDE.md`. Also read `README.md`, `docs/PHASE_1_DESIGN.md`,
`docs/PHASE_1_COMPARISON.md`, and `docs/KNOWLEDGE_AND_PRECISION_REBUILD.md`.
No project `PROJECT_AGENTS.md` or separately named GDD was found; the design
and rebuild documents supply the game direction.

Visually inspected existing 1280x720 captures in `docs/verification/`:
`ui_home.png`, `ui_acquisition.png`, `ui_contracts.png`, `ui_gameplay.png`
(empty Workshop), `ui_biosphere.png`, `ui_advanced.png`, `ui_market.png`,
`ui_research.png`, `ui_company.png`, and `ui_tutorial_market.png`.
These are historical evidence, not fresh captures of the current checkout.
Some artwork differs between captures. Code corroborates the layout findings
below; screenshot observations are explicitly attributed to those captures.
Earlier documents' walkthrough claims are retained as history, not claimed
as verification performed in this audit. No live game, browser, touch, resize,
or new capture was run. No runtime changes or publishing are part of this pass.

Retain the successful separation into focused modes, the large planet/scanner
art, contextual tool selection, hidden research nodes, visible action buttons,
autosaving, and reset/new-company confirmations. This is a menu-driven game:
the comparison and decision area can dominate; it does not need an invented
pan/zoom control. The camera is the toolkit's fixed 1280x720 `VirtualUi`
letterbox camera, and planets have explicit radii in screen composition.
No camera picking defect was demonstrated.

Implement in the order below: composition contract and shared hierarchy,
Workshop decision safety, responsive/touch access, then the remaining phase
refinements. UI-03 through UI-10 depend on UI-01/UI-02's layout decisions;
apply UI-04's responsive metrics throughout them. Finish each useful slice
with its own validation and commit. Existing touch/LOAD tasks are merged
below, not duplicated. The previous TODO had no checked completion entries;
all other outstanding work is retained in the final section.

### Verified findings and implementation tasks

- [ ] **UI-01 — Define screen decisions and recompose the shared command deck.**
  **Screens/files:** All gameplay modes; `src/ui/deck.rs::draw_command_header`,
  `draw_mode_bar`, `src/ui.rs::{HEADER, MODE_BAR}`, README/design documents.
  **Observed:** Captures show a bright green SAVE on every screen, a full-width
  utility/status header and another boxed mode bar above three gameplay columns.
  Current world, capital, reputation, and rank repeat within the active pages.
  The header consumes attention even when those facts do not affect the decision.
  **Change:** Record the seven-part UI_STYLE §1 brief per mode in README or the
  design document, including normal and minimum canvas sizes. Make the header
  compact and quiet; move manual save management to a distinct Company utility
  area, keeping visible Settings/Home access separate from gameplay decisions.
  Remove duplicate COMPANY COMMAND labels and phase-irrelevant rank/current-world
  fields; give capital one phase-appropriate home near constrained actions.
  Keep phase tabs visually subordinate to the active decision. Adapt the existing
  dashboard-style shell; do not replace it with another grid of equal cards.
  **Acceptance:** Within a glance, each mode has one obvious decision focus and
  at most 2–3 strongly emphasized regions. Save/settings never outrank Scan,
  Apply, Acquire, or Close Deal; costs and navigation remain discoverable.
  **Verify:** Compare all five modes at 1280x720 and provisional 1024x768 canvas
  sizes, including an owned world and an empty portfolio. Tap through modes,
  Settings, Home, and the relocated save controls without a keyboard.

- [ ] **UI-02 — Make Workshop one coherent intervention decision with a complete preview.**
  **Screens/files:** Empty, beginner, selected-tool, and advanced Workshop;
  `src/ui/workshop.rs::{draw_workshop, draw_tool_choice, draw_planet_stage,
  draw_inspector}`, `src/ui.rs::effect_forecast`,
  `src/state/terraforming.rs::apply_tool_with_intensity`, tool JSON.
  **Observed:** `ui_biosphere.png`/`ui_advanced.png` repeat the selected tool's
  name and forecast in opposite rails while the planet and route compete with
  two command areas. The empty screen still presents a full tool/intensity rail.
  Both previews pass only `tool.effect`; execution also applies `side_effects`.
  For example, Heat Generator changes water and atmosphere as well as temperature.
  APPLY TOOL disables for insufficient credits without naming the shortage.
  **Change:** Keep the world and its intervention inspector as the dominant
  region and a compact tool picker as support. Put one complete forecast next
  to Apply: cost, available/remaining credits, confidence, main effects, and
  side effects in the same units as current values (water percentage points,
  temperature C, atmosphere ATM). Preserve research-dependent uncertainty.
  Remove the repeated forecast and repeated intensity labels from tool rows;
  reveal description/help on selection. Tie affected current values and any
  selected buyer target to the forecast without exposing an entire market
  panel. Enlarge/reframe the world into reclaimed space, reserving the route
  and portfolio below it rather than letting decorative orbit rings cross text.
  Hide irrelevant engineering controls in the empty state; lead with Scan.
  **Acceptance:** A player can predict all disclosed consequences and cash cost
  before applying a tool, understands why an action is blocked, and can see
  the planet, changed values, and primary action together. No full forecast is
  repeated in two regions; the empty state has one useful next action.
  **Verify:** At both sizes, select Heat Generator and a multi-effect advanced
  tool, switch each unlocked intensity, test insufficient funds and environmental
  limits, then apply using touch. Compare actual resulting values with the
  preview; preserve uncertainty rather than promising an exact early outcome.

- [ ] **UI-03 — Separate salvage recovery from routine Workshop navigation.**
  **Screens/files:** Owned-world Workshop; `draw_inspector`,
  `src/game.rs::apply_action` (`ScrapPlanet`),
  `src/state.rs::{salvage_current_planet, salvage_value_for_investment}`.
  **Observed:** The SALVAGE gameplay decision shares a row with ALIEN MARKET
  navigation, violating the decision/navigation separation. It immediately
  removes the world and autosaves. Neither its label nor a nearby preview
  shows the recovery amount or loss, despite older design claims of disclosure.
  **Change:** Put a quiet but visible Recover world disclosure in the world
  decision area, separate from mode navigation. On selection, show the world,
  invested amount, exact recovered credits and loss from the authoritative
  calculation, then distinct Confirm salvage and Cancel controls. Preserve
  access when the player cannot afford tools or find a compatible buyer.
  **Acceptance:** Players can find recovery without guessing, know the loss
  before commitment, and cannot confuse navigation with an irreversible sale.
  Cancel preserves the world and credits; confirmation updates the ledger.
  **Verify:** Touch open/cancel/confirm at both sizes with zero spare credits,
  no eligible buyer, and multiple owned worlds; verify the intended world is
  removed exactly once and the next selection/recovery path remains available.

- [ ] **UI-04 — Replace uniform shrink-to-fit with readable responsive layouts.**
  **Screens/files:** All modes, purchase/settings/reset overlays;
  `src/game.rs::draw`, `src/ui.rs` logical dimensions, screen renderers,
  `src/ui/settings.rs`, toolkit `src/ui/layout.rs::VirtualUi` integration.
  **Observed:** Current layouts are fixed logical rectangles. Numerous labels
  are 8–10 logical pixels; header/tab controls are 32–34 high, and tool UP/DN
  controls are 32x22. The toolkit scales uniformly: at a 1024x768 canvas the
  content is 1024x576, so an 8-unit label becomes 6.4 pixels and a 22-unit
  target 17.6 pixels at DPR 1. This is a code-derived calculation, not a live
  small-screen observation. README does not declare a supported minimum.
  **Change:** Establish a readable type scale and minimum effective touch
  target of 44x44 CSS pixels for this game's controls. Reflow/collapse secondary
  inspectors or present them as separate views before shrinking the core
  decision. Support the documented normal/minimum sizes and choose an explicit
  narrow/mobile policy. Keep layout/hit testing in common logical coordinates
  through toolkit helpers; assess missing shared responsive capabilities there
  before writing local equivalents. Size text areas for Large text (1.15), long
  names, high balances, warnings, and expanded descriptions. Replace terse DN
  with a discoverable label when resizing its control.
  **Acceptance:** At supported sizes, costs and requirement ranges are readable,
  primary actions and dismissals are reachable, and no text/control overlap
  appears at any text setting. Touch targets meet the chosen effective size
  after scaling; large empty letterbox space is not treated as usable content.
  **Verify:** Native and actual embedded browser canvases at 1280x720 and
  1024x768, plus a proposed 390x844 narrow viewport to establish its support
  policy; test DPR/display scaling, resize, fullscreen, Standard/Large text,
  long labels and large values. Tap screen edges, modal close, tabs, and row
  selections after resize; do not claim phone support from a desktop screenshot.

- [ ] **UI-05 — Contain the tool list and make every owned world reachable by touch.**
  **Screens/files:** Dense Workshop and portfolio;
  `src/ui/workshop.rs::{draw_tool_rail, draw_tool_choice, draw_portfolio}`,
  `src/ui.rs::add_wheel_scroll_action`, game scroll action handling.
  **Observed:** `ui_advanced.png` shows the upper tool row entering the UP/DN
  strip. Code only tests intersection before drawing/hit-testing the entire
  row; it does not clip partially visible rows. Portfolio takes three worlds
  and exposes no previous/next buttons; `ScrollInventory` is wheel-only.
  Wheel routing uses old coordinate bands rather than the active list bounds.
  **Change:** Use toolkit clipping/scroll helpers for both rendering and input,
  reserve a separate adequately sized scroll strip, and prevent off-list row
  input. Add visible Previous/Next portfolio paging with position/count and
  disabled end states; keep selected worlds visible. Restrict optional wheel
  input to the active mode and actual list rectangle. Preserve tool selection
  when scrolling, and clamp offsets after list changes.
  **Acceptance:** A touch player can select the fourth and later worlds and
  every unlocked tool. Scrolling never selects a hidden row or overlaps headers,
  intensity controls, or the primary action.
  **Verify:** Both sizes with at least five worlds and all 16 tools; expand
  first/middle/last rows, page both directions, switch modes, sell/salvage a
  world and return. Use only visible controls first, then check wheel parity.

- [ ] **UI-06 — Make acquisition comparisons clearer without the nested fact cards.**
  **Screens/files:** Acquire and three/five-offer purchase view;
  `src/ui/acquisition.rs`, `src/ui/overlays/purchase.rs::{draw_purchase_modal,
  draw_scan_stats}`.
  **Observed:** `ui_contracts.png` gives six environmental facts individual
  bordered cards inside a bordered scan panel and outer modal. The route
  estimate can show a positive margin for a 2/6 match without explicitly saying
  the world cannot yet sell. `draw_scan_stats` always says composition analysis
  is locked, regardless of earned research. Acquire repeats capital and contract
  count and shows permanent scanner status labels beside its strong primary button.
  **Change:** Preserve the large selected-world view and clear offer selection,
  but replace six nested cards with an aligned environmental comparison. Remove
  redundant scanner labels/counts and capital duplicates under UI-01. Keep
  price/reserve beside Acquire, and label sub-4/6 routes as not sale-eligible:
  the shown margin excludes future engineering. Replace the unconditional lock
  prose with actual research-gated information or a contextual discovery hint.
  **Acceptance:** Players distinguish price, remaining engineering cash, and
  hypothetical return from an executable sale; selected world and primary action
  dominate without a box around every fact. Earned analysis never says locked.
  **Verify:** At both sizes, touch through all five offers and close/reopen;
  compare affordable/unaffordable, 2/6 and 4/6 routes, beginner and researched
  states. Confirm essential uncertainty and reserve warnings remain visible.

- [ ] **UI-07 — Focus Market on eligibility and comparison, with honest rotation feedback.**
  **Screens/files:** Market before/after buyer selection and refresh;
  `src/ui/market_deck.rs::{draw_world, draw_buyers, draw_deal}`,
  `src/game.rs::update`, `src/ui.rs::best_market_route`.
  **Observed:** `ui_market.png` repeats environmental values in the world profile
  and selected buyer comparison. RP/knowledge details appear on every offer,
  while the selected deal emphasizes cash. BEST PAYOUT is calculated over all
  buyers without eligibility, unlike the compatibility-first Workshop route.
  Refresh clears the selection and emits a toast; there is no persistent market
  timing state in the current renderer (the old timer helper is test-only).
  **Change:** Give the buyer comparison and selected deal most of the useful
  area; collapse duplicate world stats when the same values appear beside buyer
  ranges. Keep compact match/payout summaries in the offer list; put detailed
  RP/knowledge rewards and margin next to Close Deal on selection. Distinguish
  highest hypothetical payout from best currently eligible sale, or remove the
  recommendation badge. Add a quiet refresh countdown/state near the live offers
  and concise temporary feedback when selection expires; keep the new selection
  requirement explicit. Replace permanent coaching prose with first-use help.
  **Acceptance:** Players can compare valid choices, see all rewards before
  selling, and understand why a quote disappeared without reading a fleeting
  toast. Current state remains visible; event prose fades. Requirement failures
  use text/symbols as well as color; no ineligible buyer looks sale-ready.
  **Verify:** Both sizes with no selection, 3/6 vs 4/6 eligibility, negative
  margin, and highest-payout-but-ineligible buyer. Exercise touch selection and
  hold/return, then wait through a real refresh during inspection and confirm
  no stale offer can be accepted. Preserve tutorial's existing refresh pause.

- [ ] **UI-08 — Make orientation contextual, dismissible, and tied to actual controls.**
  **Screens/files:** All tutorial steps and ordinary help;
  `src/ui/tutorial.rs::{draw_tutorial, draw_coach, draw_acquire_hint}`,
  `src/game.rs` tutorial/mode actions, settings, README and `game_page.json`.
  **Observed:** `ui_tutorial_market.png` places the coach over the buyer heading
  and part of the deal heading. Coach positioning uses fixed coordinates and
  high/low placement, regardless of current mode. BuyPlanet says only "scan
  control below"; there is no dismiss/skip action. Completed instructions do
  disappear and Orientation can already be reopened—preserve these behaviors.
  **Change:** Derive anchors from the same layout rectangles as their targets;
  show the hint only in the relevant mode, or provide a visible route back to
  that mode. Reserve coach space so requirements/costs/actions remain visible.
  Name SCAN FOR PLANET CONTRACTS exactly and add Dismiss/Resume help without
  losing progress. Remove routine repeated explanatory prose in Workshop,
  Market and Research once learned. Remove player-facing PHASE 1 labels from
  Home/Settings during this copy pass, retaining the game's identity.
  **Acceptance:** Touch-only learners always know the next visible control;
  they can leave and resume orientation, and experienced players can dismiss it.
  No help message masks information needed to perform its instruction.
  **Verify:** Both sizes and Large text; complete New Company → scan → inspect
  → acquire → select → buyer → apply → sale or salvage → research. Navigate
  away mid-step, close the purchase view, save/load, dismiss and resume help.

- [ ] **UI-09 — Restore accessible save/history controls and use Company as a readable record.**
  **Screens/files:** Company, history, settings and save feedback;
  `src/ui/company.rs::{draw_ledger, draw_company_controls, draw_knowledge}`,
  `src/ui/overlays.rs::draw_history_modal`, `src/game.rs` persistence/actions,
  `src/ui/deck.rs::draw_mode_bar`, README and `game_page.json`.
  **Observed:** LOAD is keyboard-only despite README/Settings promising a
  Company control. Company shows four transactions; the eight-row history modal
  has no opening action emitted by current screen controls. Older retained
  transactions therefore have no visible route. Rank/reputation/capital repeat
  across header, summary and progress. All five knowledge tracks appear before
  discovery. AUTOSAVE READY depends on slot existence, not the last save result.
  **Change:** Add a separate quiet save-management group with Save, Load and
  existing confirmed reset; disable Load with a clear reason when unavailable.
  Add View ledger with touch paging/scrolling over all retained records and
  selectable details for cash flow, investment, profit and knowledge award.
  Consolidate repeated company metrics; reveal knowledge detail when earned or
  explicitly inspected. Track actual save status so a failed write leaves a
  visible retry/recovery route; successful event feedback should expire.
  Update control documentation, including Settings copy, to the shipped labels.
  **Acceptance:** A player can load and inspect earlier outcomes without a
  keyboard and understand transactions after toasts disappear. Save existence
  is never presented as proof the current state was saved. Gameplay accounting
  and save/navigation controls have distinct visual groups.
  **Verify:** At both sizes, touch Save → change state → Load, absent/corrupt
  save and failed-write paths, cancel/confirm reset, and page beyond eight ledger
  entries. Check first-company vs discovered-knowledge views and a sale/salvage
  after its notification expires. Use a disposable save for destructive checks.

- [ ] **UI-10 — Keep Research focused on the next capability and its precise blockers.**
  **Screens/files:** Early/discovered/completed/blocked Research;
  `src/ui/research.rs::{draw_research_lab, draw_branches, draw_nodes,
  draw_node_card}`, research JSON and state prerequisite helpers.
  **Observed:** `ui_research.png` gives five undiscovered-field rows permanent
  space, repeats the active branch knowledge total, and uses tiny reveal/cost
  copy. Disabled buttons say PREREQUISITE or NEED FUNDS without naming the
  missing research or which currency is short. "KN available" suggests a
  spendable balance even though knowledge is non-spendable.
  **Change:** Keep known branches and the next actionable capability prominent;
  consolidate unknown branches behind a visible discovery disclosure while
  retaining an initial concise hint. Show completed-node details on request.
  Name required research and exact RP/credit shortages beside blocked actions,
  retain costs/revealed capability before purchase, and label knowledge as earned
  progress rather than available funds. Remove repeated active-branch totals and
  decorative heading layers before resizing content under UI-04.
  **Acceptance:** Players know what to work toward and why research is blocked
  without opening unrelated screens. Early play does not present a wall of
  unknown systems; earned branches remain easy to find and inspect by touch.
  **Verify:** Both sizes and Large text with only frontier known, all branches
  discovered, completed nodes, each currency shortage, unmet prerequisites and
  long reveal text. Tap discovery disclosure, branch selection, research and
  return; verify the newly unlocked tool/intensity is discoverable in Workshop.

### Further inspection required — not established defects

- [ ] **UI-11 — Verify live feedback, modal input isolation, and the complete responsive journey.**
  **Screens/files:** Published browser/native build; `src/game.rs::draw/update`,
  `src/ui.rs::draw_game_ui`, capture setup in `src/game/capture_scene.rs` and
  `Game::begin_capture_scene`, relevant screen renderers.
  **Inspection gaps:** Historical screenshots cannot establish touch behavior,
  Large-text fit, effective minimum sizes, pointer alignment, action timing or
  modal input isolation. Notifications draw after the virtual camera ends with
  a fixed `(-490, 0)` offset: small-screen clipping/overlap is a risk to inspect,
  not a visually verified defect. Current captures reset text scale to 1.0 and
  do not establish large-text coverage. Input queues and overlapping coach/modal
  states need live checks rather than inferred click-through claims.
  **Work:** After each affected slice, exercise real controls, inspect notification
  placement during purchase/tool/research/sale/save failures and market rotation,
  and check that background actions cannot fire through overlays. If reproduced,
  fix placement with viewport-aware toolkit layout and isolate modal input.
  Capture actual supported states at 1280x720 and the agreed minimum (provisionally
  1024x768), plus the narrow viewport policy from UI-04, Standard/Large text,
  empty/dense portfolios, five offers, advanced tools, blocked research and
  recovery. Use deterministic harness scenes where useful, but verify interactions
  in the browser. Store captures directly in `docs/verification/`, replacing the
  same screen/state images; document dimensions and interaction results.
  **Acceptance:** Evidence covers UI_STYLE §9, including 2–3 attention regions,
  useful framing, readable costs, touch discovery/dismissal, persistent result
  comprehension, and no hidden/overlapping actions. Label any remaining untested
  device/browser cases honestly. Run `.\publish.ps1` without parameters after
  meaningful implementation changes and record its result; screenshots or a
  compile alone do not establish usability. This audit does not claim that run.

## Retained code-standards implementation tasks

These remain separate from the UI review. Complete the test migration before
expanding automated behavior coverage for the UI changes; preserve existing
regressions and the 800-line source gate. Pure layout changes primarily need
visual/interaction checks rather than tests mirroring drawing code.

- [ ] Extend the library API beyond data and migrate the six remaining `src/**/tests.rs` suites and test-only helpers into `tests/`. Remove their source-level test wiring and the unused production wrapper `GameSession::apply_tool` with its `allow(dead_code)`; update tests to exercise `apply_tool_with_intensity`. Remove the obsolete test-only `market_refresh_label` and its test. Organize retained coverage by feature, targeting five cases per feature without losing useful regressions (§1.4, §11).
- [ ] Add semantic validation to `src/data.rs::GameData::load` after toolkit parsing: reject duplicate/empty identifiers, unresolved tool/research/knowledge references, prerequisite cycles, invalid costs and environmental ranges, unknown effect keys, and unusable content lists. Return source/entity-labeled errors and add focused invalid-data coverage after the test migration (§5.3, §6).
- [ ] Move hardcoded economy and progression configuration from `src/state.rs` and `src/state/{progression,terraforming}.rs` into typed JSON under `assets/`: generation ranges, sale/salvage/research rewards, rank thresholds, contract counts, intensity multipliers, and forecast uncertainty. Replace research-name-based capability checks with validated data references (§5.3).
- [ ] Move player-facing labels, tutorial prompts, notifications, error templates, rank/knowledge names, and discovery hints from `src/ui/**`, `src/game.rs`, and `src/state/**` into JSON loaded through the toolkit. Keep visible control labels and tutorial references consistent (§5.3, §7.5).
- [ ] Extract cohesive helpers from functions exceeding 100 lines, including `Game::begin_capture_scene`, `Game::apply_action`, purchase-modal rendering, workshop tool/inspector rendering, market buyer/deal rendering, and research lab/node-card rendering. Move capture setup and action handling into named modules where appropriate; retain the empty-exception 800-line source gate (§2.2, §4.1).
- [ ] Centralize rank-progress and sale-eligibility calculations currently duplicated in `src/ui/company.rs` and `src/ui/market_deck.rs` with their state rules. Return named results for rank information and forecast ranges instead of tuples, and keep renderers reading results and emitting intents (§4.4, §5.1, §7.1).
- [ ] Add missing module-purpose `//!` comments to child modules under `src/ui/` and `src/state/`, and replace parameter shadowing such as `alien_index`'s `let name` in `src/artwork.rs` with descriptive distinct names (§9.2, §10.3).
