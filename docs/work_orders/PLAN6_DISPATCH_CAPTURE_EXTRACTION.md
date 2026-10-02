# Plan 6, task 3: separate action and capture responsibilities

Status: accepted 2026-10-02.
Parent: [6. Finish and prove](../MILESTONE_6_FINISH.md), ordered task 3;
preparation for the Plan 3 forecast and later persistence/action changes.
Starting revision: `bb640e6`, clean `master`, verified 2026-10-02.

## Assignment and boundary

Mode: implementation. Astra owns scope, independent review, verification
captures, publisher, documentation and commit. One `planet_trader_luna` worker,
configured as `gpt-6-luna`/`xhigh`, owns the source/script files below. No nested
delegation, other files, tests/status edits, worker publishing or commits.
Preserve all other work; return necessary scope expansion before changing it.

Goal: reduce `Game::apply_action` (219 lines) and `begin_capture_scene` (155)
below the 100-line limit through cohesive extraction before their next feature
changes. Preserve every existing action, capture preset and side-effect order.
Expose the existing shared capture wrapper's size controls for the declared
1920x1080 verification canvas; do not build another capture pipeline.

Worker-owned files:

- `src/game.rs`: declare the named `actions` module; remove the two extracted
  method bodies and move only now-unused imports to their owning child modules.
  Keep fields, constructor/update/draw, persistence, orientation and other
  methods unchanged. Keep existing public re-exports.
- `src/game/actions.rs`: move `apply_action` here as a parent-visible method
  (`pub(super)`) and extract cohesive multi-step intent handlers. Keep one
  exhaustive match over every existing `UiAction`; no ignored wildcard,
  duplicate dispatch enums, new public API or action behavior.
- `src/game/capture.rs`: retain the existing gallery functions unchanged;
  move public `Game::begin_capture_scene` here and split capture initialization,
  demo/company/advanced fixtures and view/selection setup into cohesive private
  helpers. Keep the public entry method signature unchanged for `main.rs`.
- `scripts/capture_ui.ps1`: forward `WindowWidth`, `WindowHeight` and
  `Fullscreen` to the already-supported shared wrapper parameters. Default
  width/height to 1920/1080; retain its hidden-window default. Briefly document
  that fullscreen uses the monitor framebuffer and can override requested
  dimensions. Preserve existing Scenes/Frames/OutputDir/SkipBuild behavior.

No UI/layout, game rules, data/assets, save behavior, dependency, manifest,
workspace, source-test or test changes. Do not fix the separate CI audit or add
capture scenarios/text-scale controls here. The existing oversized UI functions
remain for their owning screen slices. Every new/touched function must be at
most 100 lines and every Rust file at most 800 total physical lines.

## Behavior to preserve

- Keep each action's guard, lookup/clone, state mutation, notification tone/text,
  tutorial transition and autosave order. Keep simple assignments as dispatch
  arms and extract multi-step operations (for example acquisition, selected
  world, intervention, sale/salvage, research and mode/settings/orientation).
  Do not group actions behind a fall-through handler that silently ignores one.
- In particular retain the current settings scale cycle, unrestricted existing
  intensity assignment and immediate salvage behavior. Their planned functional
  fixes belong to later bounded slices.
- Preserve capture seed application order, the reset-session guard, settings
  scale 1.0/reduced motion, the exact demo planet and company ledger values,
  contract generation calls, research/knowledge fixtures, reset_view timing,
  mode mapping, buyer selection and advanced selected tool/scroll/intensity.
  Do not add random seeding or change the order/number of random draws.
- Private child methods can access the parent's private game state. Expose only
  the action dispatcher to its parent and the existing capture entry publicly;
  keep all extraction helpers private. Use short module-purpose comments.

## Acceptance and checks

- `Game::apply_action`, `begin_capture_scene` and every extracted helper are
  within 100 physical lines, with cohesive responsibilities and one exhaustive
  action dispatch. The source-size exception list remains empty.
- Independent review accounts for every old action arm and each capture setup
  statement/fixture. All 48 integration cases, including capture presets, remain
  unchanged and pass. Add no tests that just reproduce the extracted methods.
- Worker runs `cargo fmt --check` (normal `cargo fmt` if needed),
  `..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings`, and
  `..\rust_management\cargo.ps1 test` in the actual checkout. Report actual
  failures and completed results; wait for the shared pool rather than bypass it.
- Astra reviews the actual diff and results, then runs the project capture
  wrapper for `biosphere`, `company` and `advanced` at a 1920x1080 canvas.
  Save directly to the stable `docs/verification/ui_<scene>.png` paths, replacing
  those states in place. Inspect the images and verify the launched game exits.
  These Standard-text native captures prove capture setup after extraction;
  fullscreen browser, Large-text, touch and human acceptance remain open.
- Astra runs `.\publish.ps1` with no arguments to the authorized local preview,
  records evidence/limitations and commits all project changes before the next
  slice. Do not create scratch files, logs, alternate projects or backup captures.

Return promptly with changed files, handler/function sizes, exact commands and
exit/results, any unresolved issue, and requested versus exposed model/effort
metadata. No worker captures/publishing/docs edits or subsequent implementation.

## Accepted evidence

Astra reviewed all four implementation paths against `bb640e6`. Normalized
comparison accounts for all 36 action arms, including 19 extracted helper
bodies, and expands the capture helpers to the exact original statement order
and fixtures. Other Game methods, gallery functions and all tests are unchanged.
The dispatcher is 57 lines and capture entry is 18; the largest helper is the
existing 96-line gallery. Files remain within 800 lines (largest project Rust
file: 710). No action, RNG, persistence or UI behavior change was found.

`cargo fmt --check`, shared-wrapper all-target Clippy with `-D warnings`, and
the full test suite exited 0: 48 integration tests, including the unchanged
source-size gate. PowerShell parsing and `git diff --check` also passed.

The first hidden native capture requested 1920x1080 but produced 1920x1061
because of the window frame. Astra reran the existing wrapper with:

```powershell
.\scripts\capture_ui.ps1 -Scenes @('biosphere','company','advanced') -Frames 60 -WindowWidth 1920 -WindowHeight 1080 -Fullscreen -SkipBuild
```

All three PNGs are verified 1920x1080, Standard text, Windows native fullscreen;
the wrapper exited 0 and launched PID 37008 was independently confirmed exited.
Reviewed captures replace `docs/verification/ui_biosphere.png`, `ui_company.png`
and `ui_advanced.png` in place. The expected demo world, company ledger and
advanced-tool state render. Existing duplicate forecasts, small secondary text
and the advanced scroll-strip overlap remain for their planned UI slices.
These captures establish scene setup, not browser interaction or usability.
Large-text, browser fullscreen entry/re-entry, touch and human gates remain open.

The no-argument publisher exited 0, built Windows/WebGL releases, packaged the
same two registered assets and deployed to the authorized local preview at
`\\wsl.localhost\Ubuntu\home\kalai\dev\games\planet_trader`.
Worker configuration requested `planet_trader_luna` / `gpt-6-luna` / `xhigh`;
the delegation tools exposed no independent runtime model/effort metadata.
