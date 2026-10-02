# Plan 2: shared fullscreen shell and verification metrics

Status: shared shell/Settings implementation accepted 2026-10-02; broader
fullscreen, touch and mode-body gates remain open.
Starting revision: `bfe8545`, clean `master`, verified 2026-10-02.
Parent: [2. Navigation and visual language](../MILESTONE_2_NAVIGATION.md),
tasks 2-5's shared shell/Settings portion. Mode bodies and UI-02 follow.

## Assignment and ownership

Astra owns the bounded design, independent review, documentation, local
publisher and commit. One configured `planet_trader_luna` (`gpt-6-luna`, `xhigh`)
worker implements and performs most tests, Clippy and behavior observations.
You are not alone in this checkout: preserve other edits. No nested delegation,
commit, push, publishing, alternate build tree or next-slice implementation.

Worker allowlist:

- `assets/data/ui_text.json` (new), `src/data/ui_text.rs` (new), `src/data.rs`,
  `src/data/validation.rs`, `tests/data_validation.rs`,
  `tests/support/state_data.rs`: required typed toolkit-loaded shared shell and
  Settings copy, nonblank semantic validation and the existing minimal fixture.
- `src/ui.rs`, `src/ui/metrics.rs` (new if useful), `src/ui/deck.rs`,
  `src/ui/settings.rs`: shared metrics, quiet shell and readable Settings.
- `src/game/capture.rs`, `src/game/capture_scene.rs`, `src/game.rs` (module
  exports and startup font preparation only), `tests/capture_scenes.rs`:
  Large-text capture presets and the browser rendering correction below.
- `src/ui/font_setup.rs` (new if useful), `src/ui.rs`: prepare the existing
  toolkit font before visible drawing; no replacement font or renderer.
- `scripts/capture_ui.ps1`: document supported Large scene naming; keep the
  shared wrapper, hidden default, same build pool and process cleanup.
- `game_page.json`: player-facing fullscreen target/control metadata only.
- Stable `docs/verification/ui_<scene>.png` for `acquisition`, `biosphere`,
  `market`, `research`, `company`, `gameplay`, `settings`, and their `_large`
  equivalents. Replace existing states directly; no backup/contact-sheet files.

No other mode renderer, game action, state/economy/progression/save schema,
manifest, lock, dependency, workspace, shared toolkit or publisher changes.
No art replacement, new settings or features. Do not edit work-order status,
plans, README or TODO; report needed updates to Astra. Ask before expanding scope.

### Browser review correction: font preparation

Luna observed transient black frames on first Research/Company entry, with
WebGL errors stating that `glBindTexture` referenced deleted texture IDs 21/48.
The frames recovered, but the shared toolkit documents this custom-font atlas
growth failure and already provides preparation APIs. Fix the project integration
within this slice before accepting browser behavior.

Use the existing Rajdhani font. Prepare glyphs/sizes before queuing visible UI,
then upload the final atlas through the toolkit's `prepare_font_text` API.
Inspect the API's raw font-size semantics: prewarming uses actual rounded
`TextParams::font_size`, while ordinary toolkit drawing applies UI text scale.
Do not apply the scale twice or queue a draw before all glyphs are cached.
Cover the current normal text sizes, fitting sizes, Compact/Standard/Large,
the loaded sanitized preference, and targeted 58-point PLANET/TRADER title text.
Prefer a cohesive project font-setup helper called during `Game::new`; no
dependency, shared toolkit, rendering backend or font/theme change. Preserve
capture behavior. Document the size assumptions so future typography changes
extend preparation. No tests that mirror a font-size constant list are needed;
the deciding regression is actual browser navigation without texture errors.

After this correction, run full checks and replace the same native captures
whose font initialization changes. Astra republishes locally. Luna then uses
the existing fresh-origin save to revisit all five tabs, Settings text cycling,
Home/Continue and host entry/re-entry. Inspect console errors as well as rendered
frames. Preserve the exact fullscreen/touch limitations rather than treating
the 1920x911 CSS host fallback as 1920x1080 fullscreen proof.

## Design and preserved behavior

Use the [accepted screen briefs](../PHASE_1_DESIGN.md#screen-decision-briefs--2026-10-02).
The shared shell supports choosing a phase; the selected phase's decision stays
dominant. Settings supports changing readability/display preferences, with a
visible close control and concise guidance. Keep gameplay navigation separate
from spending/recovery actions. The user selected **1920x1080 fullscreen only**,
with that size serving as both normal and minimum support for this stage.

1. Keep the toolkit's 1280x720 logical camera and pointer conversion. At the
   supported 1920x1080 CSS canvas, its scale is 1.5. Establish a small shared
   type/spacing/control scale used by the touched renderers: body about 14
   logical pixels, supporting labels at least 12, controls at least 32 logical
   pixels in each effective interactive dimension (48 CSS pixels). Large text
   remains 1.15; preserve the existing Compact/Standard/Large preference cycle.
   Avoid unused future metrics or magic-number wrappers that add no meaning.
2. Simplify the existing two-row shell within y=12..112 so unchanged mode bodies
   remain in place. Use quiet, readable branding and visible Settings/Home;
   remove COMPANY COMMAND, global reputation/rank/current-world and capital
   duplication. Acquire, Research and Company already show current cash in their
   bodies. Workshop and Market still depend on the header, so preserve one quiet
   current-cash line there only for those two modes, with required JSON label/unit
   fields and enough room for long balances at Large. This prevents a disclosure
   regression while their owning slices move cash beside decisions. Add no panel.
   Remove the header SAVE control;
   existing Company Save remains its visible home. A visible Load control is
   still planned for Plan 5; do not claim it exists in Settings guidance.
   Remove the misleading
   AUTOSAVE READY/NEW CHARTER shell status; persistence reporting belongs to
   Plan 5/6. Keep all five phase tabs and their exact mode actions. Preserve their
   rectangles (x=26 + index*170, y=74, width=160, height=34), which already meet
   the target size and keep the untouched Research tutorial anchor aligned.
   Selected tabs
   should have a clear restrained indicator, without competing with Apply/Scan.
   Prefer spacing and one subtle divider over nested full-width bordered cards.
3. Recompose Settings within the existing modal and preserve every existing
   action, enable condition and saved preference. Allocate nonoverlapping text
   and value-button columns in each setting row; wrap supporting copy to its
   space at Standard and Large instead of drawing beneath the button. Keep
   Restart orientation and reset disclosure as existing quiet utilities; do not
   change persistence or confirmation behavior here. All copy, including values
   such as ON/OFF and text-scale names, comes from the typed UI text asset.
   Name the fullscreen row "Fullscreen preference": it reflects saved settings,
   while the browser host can enter fullscreen independently. Its supporting
   copy points browser players to Play full screen without claiming the saved
   boolean measures current browser/window state.
   Extract cohesive functions under 100 lines and add module-purpose comments.
4. Move touched shell/Settings copy into required typed JSON. Use the existing
   toolkit embedded loader and project-owned nonblank checks with useful field
   diagnostics. Do not add a generic local loader or permissive default copy.
   Keep schema groups cohesive so later modes can extend their own copy. Preserve
   existing gameplay labels in other modules. Do not add empty placeholders.
5. Extend the existing capture setup with an explicit `_large`
   suffix selecting text scale 1.15 while using the same underlying scene.
   Unsuffixed names remain Standard 1.0. Normalize once through a small named
   scene request/result if needed; do not return a tuple or spread suffix logic
   through setup helpers. Preserve all canonical presets, aliases, random seeds,
   scene ordering and fallback behavior. No persisted settings writes from
   capture setup. Retain the existing capture tests and add related table cases
   for canonical/alias/unknown names at both text sizes where meaningful.
6. Reuse the existing generated host's visible Play full screen entry/re-entry;
   do not edit generated HTML or invent a project-specific launcher. Update
   `game_page.json` to state the supported fullscreen target in player language.
   No forced browser fullscreen before a gesture or artificial size lock. Native
   window defaults and unrelated Settings fullscreen implementation stay intact.

Every Rust file <=800 physical lines; every new/touched function <=100. Prefer
named result/context structures and <=3 parameters. Keep tests in `tests/`.
The current full suite has 55 cases; preserve them. Pure drawing coordinates do
not need mirrored unit tests. Existing data/capture suites can cover meaningful
new loading, required fields, validation and scene-selection behavior.

## Verification and acceptance

Run in the actual checkout:

```powershell
cargo fmt --check
..\rust_management\cargo.ps1 clippy --all-targets '--' -D warnings
..\rust_management\cargo.ps1 test
.\scripts\capture_ui.ps1 -Scenes @('acquisition','biosphere','market','research','company','gameplay','settings','acquisition_large','biosphere_large','market_large','research_large','company_large','gameplay_large','settings_large') -Frames 60 -WindowWidth 1920 -WindowHeight 1080 -Fullscreen
```

Use ordinary formatting if needed. The full tests include the source gate; do
not repeat it separately after a successful run without a new reason. Inspect
the actual images, dimensions and launched process exit. Report shared shell
and Settings readability, focus, overlapping text/targets, and correct Large
rendering. Other mode bodies retain known defects for their owning slices; record
them without expanding this work order. No scratch logs/files/projects.

After implementation/native checks, return a bounded report and wait. Astra
reviews and runs the no-argument local preview publisher, then supplies the
loopback preview URL for a follow-up browser observation assignment on this same
slice. Use the exposed CUA browser entry points and their returned API guidance.
The installed computer-use skill covers Windows native APIs; native CUA is
disabled and this task needs browser controls. Use a fresh local origin/session
and existing visible controls; preserve any user saves.

Browser acceptance is limited to touched shared behavior: record actual
browser/canvas size and text setting, enter/re-enter fullscreen through the host,
tap/click all five tabs, Settings and Home/Continue, cycle to Large and close
Settings, then revisit tabs. Check value buttons and close at their edges after
fullscreen changes. Exercise touch events if the supported browser tool exposes
them; otherwise state the limitation rather than treating mouse clicks as touch.
Do not claim human playtesting or untouched screen acceptance. If exact physical
fullscreen/touch cannot be observed with available tools, report precise evidence
and the missing criterion. Do not fabricate viewport or interaction results.

Return actual files/symbols, commands and exits, test totals, size checks,
capture/browser evidence and limitations, plus requested configuration separately
from any independently exposed runtime model/effort metadata. Astra reviews the
actual diff and evidence, requests corrections if needed, updates plan/TODO and
commits all project changes before selecting the next slice.

## Review and verification record — 2026-10-02

Implementation, native and bounded browser review are complete. The shared shell now has quiet phase tabs and utilities,
with one temporary cash line in Workshop/Market until their decision panels
own that fact. Settings uses separated copy/value columns, wrapped guidance and
quiet company utilities. Required typed `ui_text.json` provides the touched
copy and has field-specific nonblank validation.

Astra reviewed the actual allowlisted diff and representative mode/Settings
captures. Corrections removed a decorative footer, replaced a capture tuple with
a named request, muted company utilities, retained relevant cash disclosure,
and corrected the inherited claim that Company already has a visible Load
control. The capture request now uses `base_scene` without parameter shadowing.
The fullscreen row now explicitly describes the saved preference.

Luna's checks in the actual checkout:

- Formatting and all-target Clippy with warnings denied passed.
- All 57 integration/source-gate tests passed. The capture suite has seven:
  five retained scenario tests plus two suffix/alias/fallback policy cases.
  The five data-validation cases now cover required/nonblank UI copy too.
- The prescribed 14-scene capture command passed; PID 30300 exited. Seven
  Standard and seven Large images are 1920x1080. Settings was recaptured at
  both sizes after the Save-only guidance correction; PID 42144 exited.
  Focused data validation (5/5), formatting and whitespace checks passed after
  that copy correction.
- Astra's no-argument publisher passed Windows/WebGL release builds, packaging
  and local Preview deployment. No external publishing occurred.

Native evidence uses the seven allowlisted `ui_<scene>.png` files and their
`_large` equivalents. Settings text and controls fit both sizes. The quiet tabs
and conditional cash line remain readable without new shared overlaps.
Untouched mode-body defects remain with their owning plans. Native capture
forces fullscreen while Settings reports its saved preference, so the displayed
OFF value does not prove actual window state. Standard/Large share fixed scene
profiles, but buyers/prices may differ because each session is not reseeded.
No browser, touch or human-playtest criterion is established by these captures.

The first Chrome pass reached a fresh company, guided orientation and all five
phase modes at 1920x911, DPR 1. The host used its CSS fallback: its button changed
to Leave full screen, but `document.fullscreenElement` remained null. An initial
1200x675 canvas buffer caught up to the 1920x911 CSS bounds before the successful
new-company click. Mode changes needed subsequent rendered frames and produced
transient black canvases and deleted-texture errors. That observation prompted
the bounded font correction above; it is not a passing browser regression run.

The corrected implementation caches the fitted/body size range, supported and
loaded text scales, title glyphs, punctuation and the degree symbol before one
toolkit atlas upload in `Game::new`. Astra inspected the actual helper and call
order. Formatting, all-target Clippy and all 57 tests (including the source gate)
passed again. The helper has 75 physical lines. The repeated 14-scene native
capture run passed; PID 41668 exited and all images are 1920x1080. Luna inspected
all 14; Astra independently rechecked the revised Large Settings and Research/
Company captures. The final no-argument Windows/WebGL local Preview publisher
passed.

The fresh Chrome regression uses the same loopback origin and its test charter.
Its actual expanded canvas is 1920x855 at DPR 1; the normal embedded canvas is
1200x675. All five tabs rendered successfully, including Research and Company,
and the console remained clear. Settings opened at Standard; a click near the
text-value button's right edge changed it to Large. The host's visible Leave
full screen and Play full screen controls shrank and expanded the canvas again.
`document.fullscreenElement` remained false, so this proves the CSS fallback
transition only. Luna also confirmed the Settings close-button edge, Home then
Continue, and Large Research/Company rendering. The existing tutorial overlay
remained visible in Research. No deleted-texture errors recurred. Astra opened
a separate review tab, confirmed the same dimensions, inspected readable Large
Settings and independently read an empty error/warning console, then closed that
review tab. True browser 1920x1080 fullscreen, touch input and human playtesting
remain unproved. These are retained plan gates, not claimed by this acceptance.

The allowed implementation is accepted. No economy, state/save schema,
dependency or workspace change occurred. Luna performed most verification as
requested. The configured role was `planet_trader_luna` at `gpt-6-luna`/`xhigh`;
the runtime did not expose independent model/effort metadata. The next eligible
slice consumes the complete intervention forecast in Workshop.
