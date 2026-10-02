# 2. Navigation and visual language

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-01, UI-04**.
Historical status: shipped in Phase 1; remaining acceptance below is open.

## Outcome, evidence, and gap

Players see their world and current decision first, with readable costs and
reachable actions on supported canvases. Focused modes and toolkit `VirtualUi`
already exist in [ui.rs](../src/ui.rs), [deck.rs](../src/ui/deck.rs), and
[game.rs](../src/game.rs). Fixed 1280x720 rectangles, small labels, and duplicated
header facts remain in mode bodies. The shared shell and Settings now use
readable metrics and quiet navigation. The user selected 1920x1080 fullscreen
only for this stage. Native Standard/Large captures establish the touched
layout; browser fullscreen and touch proof remain open.

## Scope and dependencies

Recompose the existing screens with minimal contextual UI. Keep current planet
art and palette, and consult [art direction](concept_art/ART_DIRECTION.md) without
adding an asset production milestone. No new dashboard, camera interaction, or
decorative panel system. Record the brief first; settle Plan 3's complete forecast
content before final Workshop sizing. Plan 6's test migration precedes new logic
coverage. Other plans adopt these shared layout decisions.

## Ordered tasks

1. **Accepted 2026-10-02:** record UI_STYLE's seven-part brief for each mode in
   [Phase 1 Direction](PHASE_1_DESIGN.md): current decision, dominant focus,
   primary action/cost, supporting/deferred facts, layout/camera, input/feedback.
   Acquire emphasizes the selected opportunity; Workshop the intervention;
   Market the buyer comparison; Research the next capability; Company the record.
2. **Shared foundation accepted 2026-10-02; wider verification remains open:**
   implement the selected 1920x1080 fullscreen-only target documented in README.
   Provide visible fullscreen entry/re-entry from the browser host page.
   Specify readable type and effective touch targets of at least 44x44 CSS pixels
   after scaling, including tabs, scrolling, and modal dismissals.
3. **Shared shell accepted 2026-10-02; contextual cash placement remains:**
   recompose `src/ui/deck.rs` and shared rectangles: quiet navigation/utilities,
   one home for relevant capital, no duplicate company/rank/world headers.
   Move manual save management into Plan 5's Company group. Keep Settings/Home
   visible and separate from spending, sale, or salvage decisions.
4. Reuse toolkit layout/pointer/clipping helpers; assess shared capability gaps
   before local alternatives. Reflow or disclose secondary content before
   shrinking text. Apply metrics to all mode renderers, purchase/reset/settings
   overlays, and tutorial anchors; preserve the dominant planet/comparison area.
5. Make text layout tolerate Large (1.15), long names, large balances, selected
   inspectors, and warnings. Extract cohesive rendering helpers as needed, move
   affected labels into JSON, and keep hit testing in the drawing coordinates.

## Acceptance and verification

Task 1's [screen-brief slice](work_orders/PLAN2_SCREEN_BRIEFS.md) is accepted
from `2edb861`: all five seven-part briefs and their README link were reviewed,
historical design text was preserved, and row/link/diff checks passed. This
establishes the design contract. No game checks or publisher were run for that
documentation change.

The [shared shell/Settings slice](work_orders/PLAN2_FULLSCREEN_SHELL.md), from
`bfe8545`, is accepted for its bounded implementation. It adds typed required
UI copy, shared metrics, quiet tabs/utilities, wrapped Settings rows and Large
capture presets. That slice retained temporary Workshop/Market header cash;
the [Workshop preview](work_orders/PLAN3_WORKSHOP_PREVIEW.md) now places its cash
beside Apply. Market's placement remains open. Startup font preparation resolves the
deleted-texture errors observed during the first browser pass.

Formatting, all-target Clippy, 57 integration/source-gate cases, 14 native
1920x1080 Standard/Large captures and the Windows/WebGL local Preview publisher
passed. Luna confirmed all five tabs, Settings value/close edges, Home/Continue,
Large Research/Company and host Leave/Play. Astra independently reviewed the
diff, native evidence and Large browser Settings. The final browser console was
clear. Browser observations were at 1920x855, DPR 1, with CSS expansion and
`document.fullscreenElement` false. They do not prove 1920x1080 browser fullscreen
or touch. Mode-body, dense-state, touch and human acceptance remain open below.

- [ ] **Visual:** each mode has one clear decision and at most 2-3 strongly
  emphasized regions; relevant costs sit by actions, and quiet utilities remain
  discoverable. Removing duplicate panels enlarges useful content.
- [ ] **Real browser/native:** 1920x1080 fullscreen, Standard/Large text,
  fullscreen entry/re-entry and display scaling
  preserve readable text, effective targets, and aligned input.
- [ ] **Real browser:** tap tabs, edge controls, selected rows, scrolling, and
  modal close after fullscreen entry/re-entry; no clipping, hidden primary action, or overlap.
  Cover empty/owned/dense states, five offers, advanced tools, and blocked research.
- [ ] **Automated:** test any extracted layout/input policy only where it has
  meaningful behavior; do not mirror draw coordinates. Run shared checks/publish
  and capture reviewed states using the established harness.

## Risks and decisions

**Display decision settled 2026-10-02:** 1920x1080 fullscreen only. Smaller and
windowed layouts are outside this stage. Toolkit changes, if required, belong in its authorized project
scope; report dependency blockers rather than creating a local competing toolkit.
