# 2. Navigation and visual language

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-01, UI-04**.
Historical status: shipped in Phase 1; remaining acceptance below is open.

## Outcome, evidence, and gap

Players see their world and current decision first, with readable costs and
reachable actions on supported canvases. Focused modes and toolkit `VirtualUi`
already exist in [ui.rs](../src/ui.rs), [deck.rs](../src/ui/deck.rs), and
[game.rs](../src/game.rs). Fixed 1280x720 rectangles, small labels, and duplicated
header facts remain. Uniform scaling does not establish touch usability at
1024x768. The README declares no supported minimum; current captures do not
prove responsive input or Large text.

## Scope and dependencies

Recompose the existing screens with minimal contextual UI. Keep current planet
art and palette, and consult [art direction](concept_art/ART_DIRECTION.md) without
adding an asset production milestone. No new dashboard, camera interaction, or
decorative panel system. Record the brief first; settle Plan 3's complete forecast
content before final Workshop sizing. Plan 6's test migration precedes new logic
coverage. Other plans adopt these shared layout decisions.

## Ordered tasks

1. Record UI_STYLE's seven-part brief for each mode in
   [Phase 1 Direction](PHASE_1_DESIGN.md): current decision, dominant focus,
   primary action/cost, supporting/deferred facts, layout/camera, input/feedback.
   Acquire emphasizes the selected opportunity; Workshop the intervention;
   Market the buyer comparison; Research the next capability; Company the record.
2. Set normal/minimum canvas sizes and narrow policy in README. Start with
   1280x720 and provisional 1024x768; inspect 390x844 before promising phone play.
   Specify readable type and effective touch targets of at least 44x44 CSS pixels
   after scaling, including tabs, scrolling, and modal dismissals.
3. Recompose `src/ui/deck.rs` and shared rectangles: quiet navigation/utilities,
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

- [ ] **Visual:** each mode has one clear decision and at most 2-3 strongly
  emphasized regions; relevant costs sit by actions, and quiet utilities remain
  discoverable. Removing duplicate panels enlarges useful content.
- [ ] **Real browser/native:** normal/minimum canvases, embedded play, chosen
  narrow policy, Standard/Large text, resize, fullscreen, and display scaling
  preserve readable text, effective targets, and aligned input.
- [ ] **Real browser:** tap tabs, edge controls, selected rows, scrolling, and
  modal close after resize; no clipping, hidden primary action, or overlap.
  Cover empty/owned/dense states, five offers, advanced tools, and blocked research.
- [ ] **Automated:** test any extracted layout/input policy only where it has
  meaningful behavior; do not mirror draw coordinates. Run shared checks/publish
  and capture reviewed states using the established harness.

## Risks and decisions

**Decision needed before final layout:** minimum supported canvas and whether
narrow portrait reflows or requires a larger/landscape canvas. Letterboxing alone
is insufficient. Toolkit changes, if required, belong in its authorized project
scope; report dependency blockers rather than creating a local competing toolkit.
