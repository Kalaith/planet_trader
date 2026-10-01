# 1. Front door and onboarding

[Plan index and shared verification](MILESTONE_PLANS.md). Owns **UI-08**.
Historical status: shipped in Phase 1; remaining acceptance below is open.

## Outcome, evidence, and gap

A new player can learn one deal through visible controls, dismiss or resume help,
and return to a saved company without confusion. Home, Settings, confirmation
flows, persisted tutorial steps, and tutorial-time buyer-refresh suspension
already exist in [game.rs](../src/game.rs), [home.rs](../src/ui/home.rs), and
[tutorial.rs](../src/ui/tutorial.rs). The coach uses fixed placement, has no
dismiss action, and can obscure the decision. Some prompts and PHASE 1 copy no
longer describe the intended player experience. Historical walkthroughs do not
cover the revised flow or fresh recovery behavior.

## Scope and dependencies

Finish the existing tutorial and front door; do not add a campaign or a separate
tutorial simulation. Retain persistent display settings and confirmed resets.
Plan 2 supplies layout anchors; Plans 3-5 supply final visible controls. Plan 6
supplies the test seam and save-error handling. Copy cleanup can start early;
final onboarding proof follows those dependencies.

## Ordered tasks

1. In `src/ui/tutorial.rs` and `src/game.rs`, map each existing `TutorialStep` to
   a visible control and success condition. Name SCAN FOR PLANET CONTRACTS and
   the actual shipped labels. Keep the sale **or salvage** route and completion
   through the Research tab; do not require a successful sale to leave help.
2. Add visible Dismiss/Resume help actions in `src/ui.rs` and the dispatcher.
   Preserve step progress across navigation and save/load. Distinguish dismissal
   from completion; define refresh suspension for active guided play so dismissing
   help does not freeze the ordinary market indefinitely.
3. Anchor coaches to shared layout rectangles and show them only in the relevant
   mode, with a visible route back when needed. Reserve their space; do not cover
   purchase cost, buyer ranges, Apply, or Close Deal. Remove learned coaching
   prose from normal screens while keeping help reopenable.
4. Align Home/Continue and Settings with Plan 6's valid/absent/unreadable-save
   states. Move affected prompts into typed toolkit-loaded JSON and update
   [README](../README.md) and [game page](../game_page.json). Remove player-facing
   PHASE 1 labels; retain the game's identity and functioning settings.

## Acceptance and verification

- [ ] **Automated:** after test migration, cover tutorial progression including
  sale/salvage, dismissal/resume, navigation interruption, persistence, and buyer
  refresh behavior. Preserve the existing Research-tab completion regression.
- [ ] **Real browser:** an unfamiliar player completes New Company -> scan ->
  inspect -> acquire -> select world -> buyer -> apply -> sale/salvage -> Research
  using touch controls only. Repeat with help dismissed and later resumed.
- [ ] **Real browser:** close the purchase view, leave the relevant mode,
  reload midway, revisit Home, Continue, and use Settings. No dead-end step,
  obscured target, lost step, accidental reset, or keyboard dependency remains.
- [ ] **Visual:** inspect each coach and Home/Settings at the shared normal and
  minimum sizes, Large text, and chosen narrow policy. Replace relevant existing
  `ui_home.png`, `ui_tutorial*.png`, and `ui_settings.png` captures directly.
- [ ] Complete the shared automated/publish gates and record actual results.

## Risks and decisions

Tutorial state, dismissed-help state, and market pause must not be conflated.
Legacy saves need defaults if a new persisted flag is introduced. Final labels
must follow the screen implementations; no new product decision beyond the
shared viewport and disclosure choices is needed.
