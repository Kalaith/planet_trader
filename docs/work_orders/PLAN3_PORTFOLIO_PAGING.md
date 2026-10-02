# Plan 3: visible owned-world paging

Status: bounded implementation accepted; broader browser/touch gates remain open.
Starting revision: `e2e3569`, clean `master`, verified 2026-10-02.
Parent: [Plan 3](../MILESTONE_3_ACQUISITION_WORKSHOP.md), remaining task 4 / UI-05.
The complete Workshop preview and tool containment are accepted dependencies.

## Ownership and boundary

Astra owns design, review, docs, local publishing and the commit. The single
configured `planet_trader_luna` worker implements at `gpt-6-luna` / `xhigh` and
performs most tests, Clippy, captures and browser observations. You are not alone
in the checkout; preserve others' edits. Do not delegate, commit, push, publish,
edit milestone status or start another slice.

Worker allowlist:

- `src/ui/workshop/world.rs`, `layout.rs`, `src/ui/workshop.rs`, and a cohesive
  new named `src/ui/workshop/portfolio.rs`: portfolio composition, page policy
  and input. `src/ui.rs`: exports and existing portfolio wheel dispatch only.
  Preserve tool clipping, the complete forecast and other modes.
- `src/game/actions.rs`: inventory paging and view reconciliation after
  successful purchase, selection, sale/salvage and Workshop entry.
- `src/game.rs`: reset/load/continue view reconciliation and small dedicated
  portfolio-view helpers only. Keep state/save/economy rules unchanged.
- `assets/data/ui_text.json`, `src/data/workshop_text.rs`: required typed
  Previous/Next/position copy and validation. Reuse the existing loader.
- `src/game/capture.rs`, `capture_scene.rs`: fixtures below and a cohesive
  extraction if the existing scene selector would exceed 100 lines.
- `tests/portfolio_paging.rs` (new), `tests/ui_input.rs`,
  `tests/capture_scenes.rs`, `tests/data_validation.rs`, and relevant existing
  `tests/support/` helpers: meaningful policy/integration/copy regressions.
- Stable captures listed below, directly in `docs/verification/`.

Astra owns this work order, plans, TODO and README. Ask before expanding the
allowlist. Do not change dependencies, manifests, workspace/toolkit, artwork,
publisher/host, save schema, selection rules, research or economy. Confirmed
salvage follows separately. No generic pagination framework is needed.

## Required behavior

1. Keep three world rows visible and add Previous, Next and an honest visible
   range/total count. Controls must remain visible with one world, with disabled
   end states. Empty portfolios retain the accepted Scan state. Owned-but-
   unselected portfolios keep their selectors and activation guidance.
2. Use real pages of three worlds. For five worlds: first page indices 0..3,
   second 3..5. Previous/Next step one page; the optional portfolio wheel uses
   the same action and policy. No keyboard is required to reach later worlds.
3. Keep the existing `inventory_scroll` view field as the first visible index;
   do not persist it. Normalize stale or non-page-aligned offsets to a valid
   page before stepping. Handle empty lists, partial last pages, very large
   offsets and either signed step direction without casts that can wrap.
4. Express page extent and navigation availability as a small named pure
   result shared by rendering and action handling. The real click/wheel paths
   must use the tested helpers. Preserve toolkit clipping for both drawing and
   input. No row may intercept a page-control or off-list click.
5. Keep explicit world activation. Buying a world does not activate it;
   sale/salvage clears the active selection. Do not change these state rules.
   Reconcile the view at these boundaries:
   - A successful selection reveals that selected world's page.
   - Loading/Continue/resetting view reveals a valid active world's page;
     absent/stale selection falls back to the first valid page.
   - Entering Workshop from another mode reveals a valid selected world.
   - Successful purchase keeps the active world's page visible when one is
     selected. With no active world, reveal the newly purchased world's page
     so the player can activate it.
   - Successful sale/salvage clamps the current page to the remaining list;
     removing the only world on the last page returns to the prior page.
     Rejected actions leave the view and session untouched.
6. Explicit Previous/Next or wheel browsing may temporarily put the active
   world on another page. Do not force the page back to that world every frame
   or on a click of the already-active Workshop tab. Reconciliation belongs at
   the transitions above, not in the draw loop. Tool selection remains intact
   while paging; preserve existing mode/tutorial transition semantics.

## Layout

Use the accepted 1920x1080 fullscreen target at Standard and Large text. Preserve
the planet's full 154-logical-pixel body and its clear investment label, the
complete preview/cash/Apply, and the current tool picker. Reuse the shared
14/12 fonts and at least 32-logical-pixel controls and world rows.

Within the current world column, an inline control strip can replace the
standalone OWNED WORLDS heading. Put Previous/Next on the ends and a compact
loaded label plus range/total between them. A strip near y=572 with rows starting
near y=608 leaves room for three 32-high rows and small gaps before y=706.
Adjust measured spacing as needed. The two Workshop hints may become a little
shorter above this strip, but both lines must remain at least supporting-text
size and clear of the planet, strip and rows. Keep their highlight anchored to
the actual first visible row. No duplicated heading or smaller body text is
needed to fit the controls. Check long world names, first/last pages and Large.

All new copy is required typed JSON with field-specific validation. Reuse the
prepared ASCII font set. Keep Rust files <=800 physical lines and new/touched
functions <=100; prefer cohesive named results and <=3 parameters.

## Tests and captures

Preserve the existing 66 integration/source-gate cases. Add roughly five grouped
policy cases covering empty/single/exact/partial pages, both directions and
disabled ends, stale/huge offsets, selected-world reveal versus explicit browsing,
and clamping after removal. Include the production transition policy in these
checks rather than recreating pagination in the tests. Extend input coverage
where the viewport/control boundary changes, including clipped-row exclusion.
Extend required-copy and capture coverage as useful; avoid drawing-coordinate
snapshots and new source tests.

Add deterministic capture fixtures using the existing planet helpers:

- `portfolio_first`: five distinct worlds, first selected, first three rows.
  Include a long world name; the complete forecast stays present.
- `portfolio_last`: five worlds, fifth selected, partial last page, Previous
  enabled and Next disabled.
- `portfolio_unselected`: five owned worlds, no active selection, second page
  visible so the later-world activation path is clear.
- `portfolio_after_removal`: the only world on a four-world portfolio's last
  page has been removed. Show the resulting three-world first page and no
  active selection using the same reconciliation policy as production.

Capture these four plus `biosphere`, `workshop_multi` and `tutorial_workshop`,
all at Standard and `_large`, using the existing hidden wrapper:

```powershell
cargo fmt --check
..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings
..\rust_management\cargo.ps1 test
.\scripts\capture_ui.ps1 -Scenes @('portfolio_first','portfolio_last','portfolio_unselected','portfolio_after_removal','biosphere','workshop_multi','tutorial_workshop','portfolio_first_large','portfolio_last_large','portfolio_unselected_large','portfolio_after_removal_large','biosphere_large','workshop_multi_large','tutorial_workshop_large') -Frames 60 -WindowWidth 1920 -WindowHeight 1080 -Fullscreen
```

Inspect every capture and actual dimensions; verify the launched process exits.
Report native results and wait for review. Astra then runs the no-argument local
publisher. Use the existing local test charter through Continue at
`http://127.0.0.1:56461/planet_trader/`; do not create/reset a company or replace
its save. Ordinary local gameplay is authorized. Acquire enough affordable
worlds to reach a later page if the existing balance allows; select it, page
back/forward, leave/return to Workshop and check the selected page is revealed.
Observe disabled ends, wheel parity if available, Large and final console.
Do not spend time on new fullscreen tooling: the visible browser fallback is
1920x855; native captures cover 1920x1080 and true browser fullscreen/touch stay
open. Report unreachable dense/removal cases honestly; native fixtures and
policy tests do not count as human playtesting.

## Acceptance and stop conditions

A world beyond the third can be selected through visible controls, navigation
has correct end states and a useful position, and list mutations/return paths
leave a valid page. All previously accepted forecast, cash, tool clipping and
tutorial behavior stays intact. No new state rule or save behavior is added.

Return exact files/symbols, commands and exits, test totals, image/process
evidence, browser observations and limits, plus configured versus independently
exposed model/effort metadata. Stop for scope uncertainty or a genuine blocker;
do not bypass workspace failures or create scratch copies/logs. Astra accepts,
updates docs and commits all changes before choosing the next slice.

## Review and verification — 2026-10-02

`PortfolioPage` is the shared pure result for three-world extents and end
availability. Rendering, button/wheel actions and transition reconciliation
use it. Selection, load/Continue and entry from another mode reveal the active
page; explicit browsing and repeated Workshop-tab clicks preserve the page.
Purchase reveals the active or newly acquired world without activating it.
Successful removal clamps the current page. Existing rejection paths leave
the view unchanged.

Review corrected 31-high rows, abbreviated Previous copy, the missing owned-world
label and an unused calculation. Row clicks now use half-open clipped bounds:
the outer bottom edge cannot select a hidden row, and the shared edge between
two rows selects only one. Capture setup now applies the page after view reset;
first/last fixtures select Heat Generator to retain the complete preview.
The expanded capture selector was split to keep functions within 100 lines.

Luna ran `cargo fmt --check`, shared-wrapper all-target Clippy with `-D warnings`,
and the full shared-wrapper test suite: all passed, with 73 integration/source
gate cases. Review then removed one redundant new capture-profile case whose
assertions were already covered in the existing suite. Formatting, all-target
Clippy and `..\rust_management\cargo.ps1 test --test capture_scenes` passed after
that test-only cleanup (8 capture tests). The final suite contains 72 cases;
the full suite was not repeated for removing the duplicate. Added unique cases
cover five page-policy groups and row input; existing capture and required-copy
cases also cover the new profiles and a missing position placeholder. The first
test pass found the inclusive-boundary defect; final checks cover its correction.

The prescribed 14-scene native capture command completed. All images are
1920x1080 at Standard/Large text; PID 38980 exited. Luna inspected every image.
Astra independently inspected first Standard/Large, last Large, unselected
Standard, after-removal Large, tutorial Large, biosphere Standard and the
multi-effect Large capture. Paging, long names, disabled ends, the selected
world, complete forecast/cash/Apply and tutorial spacing remain readable.
The normal and minimum supported dimensions are both 1920x1080. These captures
do not establish actual touch or physical browser fullscreen.

Astra ran `.\publish.ps1` without parameters in this checkout. Windows and
WebGL release builds, packages and local Preview deployment completed with
exit 0 (session 92319). No external publication was requested or performed.
The user requested finishing and committing this slice to conserve usage before
the full browser protocol was complete. Record completed observations and open
checks below; no human playtest or physical browser fullscreen is claimed.
Stop after this commit. Confirmed salvage remains the next planned slice.

The rebuilt browser preview loaded the existing charter at the local origin:
Continue Company was available, with 7667 CR and one owned world. At the user's
stop request Luna ended the check before Continue and made no save changes.
Live paging, wheel parity, selection/return, Large text, viewport geometry and
console checks for this slice remain open. Native fixtures and policy tests
supply the bounded implementation evidence, not human playtesting.
Luna closed its verification tab. Astra stopped the task-owned local preview
HTTP server and verified no listener remained on port 56461.

The requested worker configuration was `planet_trader_luna` / `gpt-6-luna` /
`xhigh`. Independent runtime model/effort selection metadata was not exposed.
